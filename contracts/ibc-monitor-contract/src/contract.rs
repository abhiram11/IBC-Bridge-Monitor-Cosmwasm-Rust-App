// src/contract.rs

#[cfg(not(feature = "library"))]
use cosmwasm_std::entry_point;
use cosmwasm_std::{
    to_json_binary, Binary, Deps, DepsMut, Env, IbcMsg, IbcTimeout, MessageInfo, Response, StdResult,
};

use crate::error::ContractError;
use crate::msg::{ConfigResponse, ExecuteMsg, IbcMonitorPacket, InstantiateMsg, QueryMsg};
use crate::state::{Config, CONFIG};

// Our IBC protocol version identifier. When the relayer creates a channel,
// both networks must agree on this string or the channel fails to open.
pub const IBC_VERSION: &str = "ibc-monitor-v1";

// ---------------------------------------------------------------------------
// EDUCATIONAL NOTE: Instantiate
// ---------------------------------------------------------------------------
// This function runs exactly once when the contract is deployed.
// It sets up our initial state (the `Config` struct) in the `CONFIG` Item.
#[cfg_attr(not(feature = "library"), entry_point)]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    msg: InstantiateMsg,
) -> Result<Response, ContractError> {
    // If the user provided an admin, validate that it's a real blockchain address.
    // Otherwise, default to the address that deployed this contract (info.sender).
    let admin = match msg.admin {
        Some(admin_addr) => deps.api.addr_validate(&admin_addr)?,
        None => info.sender,
    };

    let config = Config {
        admin: admin.to_string(),
        packets_sent: 0,
        packets_received: 0,
    };

    // `deps.storage` allows us to interact with the underlying database securely.
    CONFIG.save(deps.storage, &config)?;

    // Return a Response. We can add "attributes" which act like logs or events.
    Ok(Response::new()
        .add_attribute("method", "instantiate")
        .add_attribute("admin", config.admin))
}

// ---------------------------------------------------------------------------
// EDUCATIONAL NOTE: Execute
// ---------------------------------------------------------------------------
// This function routes all execution messages triggered by users.
// We match on the Enum variant, then call smaller helper functions to keep code clean.
#[cfg_attr(not(feature = "library"), entry_point)]
pub fn execute(
    deps: DepsMut,
    env: Env,
    _info: MessageInfo,
    msg: ExecuteMsg,
) -> Result<Response, ContractError> {
    match msg {
        ExecuteMsg::SendPacket {
            channel_id,
            message,
        } => execute_send_packet(deps, env, channel_id, message),
    }
}

pub fn execute_send_packet(
    deps: DepsMut,
    env: Env,
    channel_id: String,
    message: String,
) -> Result<Response, ContractError> {
    // 1. Load and update state
    // We mutably load our Config so we can increment the `packets_sent` counter.
    let mut config = CONFIG.load(deps.storage)?;
    config.packets_sent += 1;
    CONFIG.save(deps.storage, &config)?;

    // 2. Prepare the packet payload
    // We instantiate our custom packet structure...
    let packet = IbcMonitorPacket::Ping { message };
    
    // ...and serialize it down to JSON bytes (Binary in cosmwasm)
    let msg_binary = to_json_binary(&packet)?;

    // 3. Create the IBC Action
    // Instead of doing something locally on this chain, we return an `IbcMsg::SendPacket`.
    // The CosmWasm framework will intercept this return object and route it to the relayer.
    // We calculate a timeout representing a timestamp in the future.
    let timeout = IbcTimeout::with_timestamp(env.block.time.plus_seconds(120));
    
    let ibc_msg = IbcMsg::SendPacket {
        channel_id: channel_id.clone(),
        data: msg_binary,
        timeout,
    };

    // Return the response, attaching the `IbcMsg` to the messages vector
    Ok(Response::new()
        .add_message(ibc_msg)
        .add_attribute("method", "execute_send_packet")
        .add_attribute("channel_id", channel_id))
}

// ---------------------------------------------------------------------------
// EDUCATIONAL NOTE: Query
// ---------------------------------------------------------------------------
// Queries are strictly READ-ONLY. Because they don't modify the blockchain,
// they cost zero gas. We use `Deps` (immutable) instead of `DepsMut` (mutable).
#[cfg_attr(not(feature = "library"), entry_point)]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetConfig {} => to_json_binary(&query_config(deps)?),
    }
}

pub fn query_config(deps: Deps) -> StdResult<ConfigResponse> {
    let config = CONFIG.load(deps.storage)?;
    Ok(ConfigResponse {
        admin: config.admin,
        packets_sent: config.packets_sent,
        packets_received: config.packets_received,
    })
}
