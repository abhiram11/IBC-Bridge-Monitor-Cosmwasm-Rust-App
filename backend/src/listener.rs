use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use std::sync::mpsc::Sender;
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};
use tracing::{error, info};

use crate::models::RawIbcEvent;

/// This async listener will connect to a Tendermint WebSocket endpoint.
/// We use `async` here because network I/O is perfectly suited for asynchronous scheduling,
/// allowing a single OS thread (or a few) to handle many concurrent connections without blocking.
///
/// * `chain_id`: The ID of the chain we are listening to.
/// * `ws_url`: The Tendermint websocket endpoint (e.g. `ws://localhost:26657/websocket`)
/// * `tx`: The Standard Library MPSC (Multi-Producer, Single-Consumer) sender. We send data 
///         across this channel to our dedicated event processor thread.
pub async fn start_tendermint_listener(
    chain_id: String,
    ws_url: String,
    tx: Sender<RawIbcEvent>,
) {
    info!("Starting Tendermint listener for {} at {}", chain_id, ws_url);

    // 1. Connect to the WebSocket
    let (mut ws_stream, _) = match connect_async(&ws_url).await {
        Ok(stream) => stream,
        Err(e) => {
            error!("Failed to connect to Websocket for {}: {}", chain_id, e);
            return;
        }
    };

    info!("Successfully connected to {} WebSocket", chain_id);

    // 2. Subscribe to IBC packet events (Tx events)
    // Tendermint provides a streaming RPC that accepts a JSON subscription.
    let subscribe_msg = json!({
        "jsonrpc": "2.0",
        "method": "subscribe",
        "params": ["tm.event='Tx'"], // We listen to all transactions
        "id": 1
    });

    if let Err(e) = ws_stream
        .send(Message::Text(subscribe_msg.to_string().into()))
        .await
    {
        error!("Error sending subscribe message for {}: {}", chain_id, e);
        return;
    }

    // 3. Listen for incoming messages in a loop
    while let Some(msg) = ws_stream.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                // If it's a standard text message, we send the raw JSON String over the thread channel
                // to be processed. This demonstrates how async data collection can pipe data 
                // into a synchronous OS thread for CPU-heavy processing or batch DB writing.
                let event = RawIbcEvent {
                    chain_id: chain_id.clone(),
                    raw_json: text.to_string(),
                };

                // send() will move the `event` into the channel. 
                // Note: std::sync::mpsc::Sender is synchronous, so if the channel is unbounded,
                // it won't block the async task. In a real highly concurrent system with tokio, 
                // you might prefer tokio::sync::mpsc to avoid potential blocking in the async runtime. 
                if let Err(e) = tx.send(event) {
                    error!("Failed to send event to worker thread (channel closed): {}", e);
                    break;
                }
            }
            Ok(Message::Close(_)) => {
                info!("WebSocket for {} closed gracefully.", chain_id);
                break;
            }
            Err(e) => {
                error!("WebSocket error for {}: {}", chain_id, e);
                break;
            }
            _ => { /* Ignore Ping/Pong or binary data for now */ }
        }
    }

    info!("Listener for {} has exited.", chain_id);
}
