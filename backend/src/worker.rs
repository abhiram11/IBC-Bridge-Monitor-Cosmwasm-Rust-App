use serde_json::Value;
use sqlx::{Pool, Sqlite};
use std::sync::mpsc::Receiver;
use tokio::runtime::Runtime;
use tracing::{error, info};

use crate::models::{IbcPacket, RawIbcEvent};

/// Spawns a dedicated OS thread for processing events.
/// This demonstrates how to bridge asynchronous networking tasks with synchronously
/// managed OS threads using standard standard library channels (`mpsc`).
///
/// We spawn a new `std::thread`, and inside this thread, we will continuously
/// block and await new messages on the `Receiver`.
pub fn spawn_event_worker(rx: Receiver<RawIbcEvent>, pool: Pool<Sqlite>) {
    std::thread::spawn(move || {
        info!("Dedicated Event Worker OS thread has started.");

        // `sqlx` requires an asynchronous runtime to execute queries.
        // Even though we are on a synchronous OS thread, we can instantiate
        // a lightweight local Tokio runtime to run our database insertions!
        let rt = match Runtime::new() {
            Ok(runtime) => runtime,
            Err(e) => {
                error!("Failed to create local Tokio runtime in worker thread: {}", e);
                return;
            }
        };

        // We block on `rx.recv()`. This puts the thread to sleep until a new event
        // is pushed to the channel from one of our async listeners.
        // This is highly efficient and avoids CPU spinning.
        while let Ok(event) = rx.recv() {
            // Attempt to parse the large raw JSON string.
            // In a highly optimized relayer we might do this via zero-copy deserialization,
            // but `serde_json::Value` is reliable and easy for extracting specific nested fields.
            if let Ok(parsed) = serde_json::from_str::<Value>(&event.raw_json) {
                // If we successfully extract a packet, we use the local runtime
                // to execute the async database insertion synchronously relative to this thread.
                if let Some(packet) = extract_packet_from_json(&event.chain_id, &parsed) {
                    let pool_clone = pool.clone();
                    rt.block_on(async {
                        if let Err(e) = insert_packet(&pool_clone, packet).await {
                            error!("Failed to insert packet into database: {}", e);
                        } else {
                            info!("Successfully recorded an IBC packet in the database!");
                        }
                    });
                }
            }
        }

        info!("Event Worker OS thread has terminated.");
    });
}

/// A helper function to grok the deeply nested Tendermint JSON structure.
/// Tendermint events are structurally complex: data -> value -> TxResult -> result -> events
fn extract_packet_from_json(chain_id: &str, json: &Value) -> Option<IbcPacket> {
    // Navigate the JSON to find the events array.
    // We use Rust's `pointer` method which is a fantastic way to query nested JSON (RFC 6901).
    let events = json.pointer("/result/data/value/TxResult/result/events")?.as_array()?;

    // Look for an event of type `send_packet` or `recv_packet`.
    for event in events {
        if let Some(event_type) = event.get("type").and_then(|t| t.as_str()) {
            if event_type == "send_packet" || event_type == "recv_packet" {
                let attributes = event.get("attributes")?.as_array()?;
                
                // Extract relevant attributes
                let mut seq = 0;
                let mut src_port = String::new();
                let mut src_chan = String::new();
                let mut dst_port = String::new();
                let mut dst_chan = String::new();
                let mut pkt_data = String::new();

                for attr in attributes {
                    let key = attr.get("key").and_then(|k| k.as_str()).unwrap_or("");
                    let val = attr.get("value").and_then(|v| v.as_str()).unwrap_or("");

                    match key {
                        "packet_sequence" => seq = val.parse().unwrap_or(0),
                        "packet_src_port" => src_port = val.to_string(),
                        "packet_src_channel" => src_chan = val.to_string(),
                        "packet_dst_port" => dst_port = val.to_string(),
                        "packet_dst_channel" => dst_chan = val.to_string(),
                        "packet_data_hex" => pkt_data = val.to_string(), // Some cosmos versions use hex
                        "packet_data" => pkt_data = val.to_string(),
                        _ => {}
                    }
                }

                // If we found a valid sequence number, construct the packet!
                if seq > 0 {
                    return Some(IbcPacket {
                        id: None,
                        chain_id: chain_id.to_string(),
                        sequence: seq,
                        source_port: src_port,
                        source_channel: src_chan,
                        destination_port: dst_port,
                        destination_channel: dst_chan,
                        data: pkt_data,
                        timestamp: None, // DB auto-fills timestamp
                    });
                }
            }
        }
    }

    None
}

/// Asynchronously inserts the packet into SQLite.
async fn insert_packet(pool: &Pool<Sqlite>, packet: IbcPacket) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO ibc_packets (chain_id, sequence, source_port, source_channel, destination_port, destination_channel, data)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind(packet.chain_id)
    .bind(packet.sequence)
    .bind(packet.source_port)
    .bind(packet.source_channel)
    .bind(packet.destination_port)
    .bind(packet.destination_channel)
    .bind(packet.data)
    .execute(pool)
    .await?;

    Ok(())
}
