// src/state.rs

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

// This is where we define the storage mapper using cw_storage_plus. 
// Item allows us to store a single struct under a specific key.
use cw_storage_plus::Item;

// ---------------------------------------------------------------------------
// EDUCATIONAL NOTE: Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema
// ---------------------------------------------------------------------------
// These are Rust "Derive Macros". They automatically write boilerplate code for us.
// - Serialize/Deserialize allows this struct to be converted to/from JSON/Binary.
// - Clone allows us to easily duplicate the struct in memory.
// - Debug lets us print the struct to the console during testing using `{:?}`.
// - PartialEq allows us to use `==` to compare two structs.
// - JsonSchema generates a JSON schema map for frontends to understand our data shape.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Config {
    // We store the admin address in case we want to restrict certain functions
    pub admin: String,
    
    // Total count of packets this contract has sent out across the IBC bridge
    pub packets_sent: u64,
    
    // Total count of packets this contract has successfully received
    pub packets_received: u64,
}

// ---------------------------------------------------------------------------
// EDUCATIONAL NOTE: Storage Keys
// ---------------------------------------------------------------------------
// CosmWasm uses a key-value store. "Item" is an abstraction that handles
// serializing/deserializing our `Config` struct and writing it to the 
// specific byte string key "config" in the blockchain state.
// We make it `pub const` so it's accessible anywhere in our contract.
pub const CONFIG: Item<Config> = Item::new("config");
