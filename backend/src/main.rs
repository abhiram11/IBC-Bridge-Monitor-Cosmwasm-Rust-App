// =============================================================================
//  IBC Bridge Monitor — Backend (Axum + Multi-Threaded Event Processing)
// =============================================================================
//
//  ARCHITECTURE OVERVIEW
//  ---------------------
//  This binary spins up THREE concurrent workloads:
//
//  1. **Async WebSocket Listeners** (Tokio tasks)
//     Two `tokio::spawn` tasks connect to Chain A and Chain B Tendermint
//     WebSocket endpoints. They receive raw JSON events and forward them
//     through an `std::sync::mpsc` channel.
//
//  2. **Dedicated Event-Processor OS Thread** (`std::thread::spawn`)
//     A single OS thread blocks on the receiving end of the `mpsc` channel.
//     When an event arrives it parses the JSON, extracts IBC packet fields,
//     and writes the record into SQLite. This demonstrates how to offload
//     CPU-bound or blocking work from the async runtime.
//
//  3. **Axum HTTP Server** (Tokio)
//     Serves a REST API (`GET /api/packets`) that the React frontend polls.
//
//  Data flow:
//
//    Chain A WS  ──┐
//                  ├──▶ mpsc channel ──▶ Worker Thread ──▶ SQLite
//    Chain B WS  ──┘                                         │
//                                                            ▼
//                              Axum  ◀── GET /api/packets ───┘
//
// =============================================================================

// Declare the sub-modules so the Rust compiler knows about them.
// Each `mod` statement tells Rust to look for a corresponding `.rs` file.
mod api;
mod db;
mod listener;
mod models;
mod worker;

use std::sync::mpsc; // Standard library Multi-Producer, Single-Consumer channel
use tower_http::cors::{Any, CorsLayer};
use tracing::info;

/// The `#[tokio::main]` macro transforms this `async fn main()` into a regular
/// `fn main()` that boots a multi-threaded Tokio runtime underlying the entire
/// application. Every `async` operation (HTTP serving, WebSocket listening) runs
/// cooperatively on this runtime's thread pool.
#[tokio::main]
async fn main() {
    // -------------------------------------------------------------------------
    //  Step 1: Initialize structured logging via `tracing-subscriber`
    // -------------------------------------------------------------------------
    // `tracing` is the de-facto logging framework in the Rust async ecosystem.
    // It is *span-aware*, meaning it can propagate context across `.await` points.
    tracing_subscriber::fmt::init();
    info!("IBC Bridge Monitor Backend starting up...");

    // -------------------------------------------------------------------------
    //  Step 2: Initialize the SQLite database
    // -------------------------------------------------------------------------
    // We use a file-based SQLite database so data persists across restarts.
    // `init_db` also runs our migration (CREATE TABLE IF NOT EXISTS ...).
    let db_pool = db::init_db("sqlite://ibc_monitor.db?mode=rwc")
        .await
        .expect("Failed to initialize database");

    info!("Database initialized successfully.");

    // -------------------------------------------------------------------------
    //  Step 3: Create the std::sync::mpsc channel
    // -------------------------------------------------------------------------
    // `mpsc::channel()` returns a (Sender, Receiver) pair.
    //
    // WHY std::sync::mpsc instead of tokio::sync::mpsc?
    //   - Our receiver lives on a dedicated OS thread (not a Tokio task).
    //     The std channel's `.recv()` is a true blocking call — perfect for
    //     an OS thread that has nothing else to do while waiting.
    //   - Senders are `Send + Sync` and can be `.clone()`d for each listener.
    //   - In production, if you ever need back-pressure or want to avoid any
    //     chance of blocking an async task, switch to `tokio::sync::mpsc`.
    let (tx, rx) = mpsc::channel::<models::RawIbcEvent>();

    // -------------------------------------------------------------------------
    //  Step 4: Spawn the dedicated Event Worker OS thread
    // -------------------------------------------------------------------------
    // `worker::spawn_event_worker` calls `std::thread::spawn` internally.
    // We hand it the Receiver and a clone of the DB pool.
    // This thread will run for the lifetime of the process.
    worker::spawn_event_worker(rx, db_pool.clone());
    info!("Event Worker thread spawned.");

    // -------------------------------------------------------------------------
    //  Step 5: Spawn async WebSocket listener tasks
    // -------------------------------------------------------------------------
    // `tx.clone()` gives us a second Sender (multi-producer!) so both listeners
    // can push events into the same channel independently.
    //
    // The URLs below match the Docker Compose port mappings:
    //   Chain A → localhost:26657
    //   Chain B → localhost:26659
    let tx_chain_a = tx.clone();
    tokio::spawn(async move {
        listener::start_tendermint_listener(
            "chain-a".to_string(),
            "ws://localhost:26657/websocket".to_string(),
            tx_chain_a,
        )
        .await;
    });

    // We move the original `tx` into the second listener (no clone needed for
    // the last producer — avoids an unnecessary atomic increment).
    tokio::spawn(async move {
        listener::start_tendermint_listener(
            "chain-b".to_string(),
            "ws://localhost:26659/websocket".to_string(),
            tx,
        )
        .await;
    });

    info!("WebSocket listeners spawned for Chain A and Chain B.");

    // -------------------------------------------------------------------------
    //  Step 6: Build and start the Axum HTTP server
    // -------------------------------------------------------------------------
    // We add a permissive CORS layer so the React frontend (running on a
    // different port) can call our API without browser cross-origin errors.
    let cors = CorsLayer::new()
        .allow_origin(Any)            // Allow any origin (fine for local dev)
        .allow_methods(Any)           // Allow GET, POST, etc.
        .allow_headers(Any);          // Allow any headers

    let app = api::create_router(db_pool).layer(cors);

    let bind_addr = "0.0.0.0:3001";
    info!("Axum HTTP server listening on {}", bind_addr);

    // `axum::serve` runs the server on the Tokio runtime. This call blocks
    // (awaits) forever, keeping the process alive.
    let listener = tokio::net::TcpListener::bind(bind_addr)
        .await
        .expect("Failed to bind TCP listener");

    axum::serve(listener, app)
        .await
        .expect("Axum server exited unexpectedly");
}
