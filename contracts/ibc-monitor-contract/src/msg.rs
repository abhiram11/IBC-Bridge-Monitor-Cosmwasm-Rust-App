// src/msg.rs

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// EDUCATIONAL NOTE: Struct vs Enum for Messages
// ---------------------------------------------------------------------------
// - We use a `struct` for `InstantiateMsg` because the contract only has ONE
//   way to be created.
// - We use an `enum` for `ExecuteMsg` and `QueryMsg` because there can be
//   MANY different functions a user can trigger, and an enum acts as a router.
// Notice the `#[serde(rename_all = "snake_case")]` attribute - this ensures
// that our Rust PascalCase variants become snake_case JSON keys (e.g., SendPacket -> send_packet).

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub struct InstantiateMsg {
    // We can explicitly set an admin, or let the contract set it to the sender.
    // Option<String> means the user can pass `null` (None) or a string (Some).
    pub admin: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExecuteMsg {
    /// Triggers the contract to send a custom IBC packet over a specific channel.
    SendPacket {
        /// The port/channel we created using Hermes
        channel_id: String,
        /// Our custom string payload that we want to send over the bridge
        message: String,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum QueryMsg {
    /// Requests the current configuration and stats.
    GetConfig {},
}

// ---------------------------------------------------------------------------
// EDUCATIONAL NOTE: Custom IBC Packets
// ---------------------------------------------------------------------------
// When data moves across the IBC bridge, it is just defined as "raw bytes".
// We need to define exactly what structure those bytes represent.
// This is our custom defined packet payload.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum IbcMonitorPacket {
    /// In this case, our packet is just an enum with a single variant holding a string.
    Ping { message: String },
}

// This struct defines what `GetConfig` returns
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct ConfigResponse {
    pub admin: String,
    pub packets_sent: u64,
    pub packets_received: u64,
}
