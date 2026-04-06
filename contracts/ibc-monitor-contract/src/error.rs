// src/error.rs

use cosmwasm_std::StdError;
use thiserror::Error;

// ---------------------------------------------------------------------------
// EDUCATIONAL NOTE: Custom Error Handling with `thiserror`
// ---------------------------------------------------------------------------
// Returning standard strings or generic errors is bad practice in Rust.
// Instead, we use an Enum to strictly define every single way our contract
// can fail. `thiserror` wraps these into beautiful, readable messages.
// This allows the frontend to easily parse matching JSON error strings instead
// of trying to regex raw text.

#[derive(Error, Debug)]
pub enum ContractError {
    // We map `StdError` (errors coming from the CosmWasm framework itself, 
    // like "failed to serialize JSON") directly to our ContractError.
    #[error("{0}")]
    Std(#[from] StdError),

    // Used if someone tries to call an admin function but they are not the admin.
    #[error("Unauthorized: You are not the admin")]
    Unauthorized {},

    // Used in our IBC logic if the versions do not match during handshakes
    #[error("Invalid IBC channel version. Expected {expected}, got {actual}")]
    InvalidIbcVersion { expected: String, actual: String },

    // Used if we try to send a packet over a channel that hasn't been established
    #[error("No such IBC channel found: {0}")]
    NoSuchChannel(String),

    // Any other custom errors can be explicitly added here!
}
