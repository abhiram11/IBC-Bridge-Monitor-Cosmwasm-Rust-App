// src/ibc.rs

#[cfg(not(feature = "library"))]
use cosmwasm_std::entry_point;
use cosmwasm_std::{
    from_json, DepsMut, Env, Ibc3ChannelOpenResponse, IbcBasicResponse, IbcChannelCloseMsg, IbcChannelConnectMsg,
    IbcChannelOpenMsg, IbcChannelOpenResponse, IbcPacketAckMsg, IbcPacketReceiveMsg,
    IbcPacketTimeoutMsg, IbcReceiveResponse, StdResult,
};

use crate::contract::IBC_VERSION;
use crate::error::ContractError;
use crate::msg::IbcMonitorPacket;
use crate::state::CONFIG;

// ---------------------------------------------------------------------------
// EDUCATIONAL NOTE: IBC Entry Points
// ---------------------------------------------------------------------------
// These entry points must exist for CosmWasm to know how to handle IBC operations.
// The flow is:
// 1. Channel Open Handshake (ibc_channel_open)
// 2. Channel Connect Confirmation (ibc_channel_connect)
// 3. Receive Packets / Ack Packets (ibc_packet_receive / ibc_packet_ack)

// Handles the `ChanOpenTry` / `ChanOpenInit` phase.
// This is where we validate that the channel config and version strings match.
#[cfg_attr(not(feature = "library"), entry_point)]
pub fn ibc_channel_open(
    _deps: DepsMut,
    _env: Env,
    msg: IbcChannelOpenMsg,
) -> Result<IbcChannelOpenResponse, ContractError> {
    // Determine the version string the other side is asking for
    let version = match msg.clone() {
        IbcChannelOpenMsg::OpenInit { channel } => channel.version,
        IbcChannelOpenMsg::OpenTry {
            counterparty_version,
            ..
        } => counterparty_version,
    };

    // If their version doesn't match our version, we reject the channel!
    if version != IBC_VERSION {
        return Err(ContractError::InvalidIbcVersion {
            expected: IBC_VERSION.to_string(),
            actual: version,
        });
    }

    Ok(Some(Ibc3ChannelOpenResponse {
        version: IBC_VERSION.to_string(),
    }))
}

// Handshake completed successfully!
#[cfg_attr(not(feature = "library"), entry_point)]
pub fn ibc_channel_connect(
    _deps: DepsMut,
    _env: Env,
    _msg: IbcChannelConnectMsg,
) -> StdResult<IbcBasicResponse> {
    // We could store the channel_id in our state here if we wanted to enforce
    // that messages can only go over this one channel.
    Ok(IbcBasicResponse::new().add_attribute("method", "ibc_channel_connect"))
}

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn ibc_channel_close(
    _deps: DepsMut,
    _env: Env,
    _msg: IbcChannelCloseMsg,
) -> StdResult<IbcBasicResponse> {
    Ok(IbcBasicResponse::new().add_attribute("method", "ibc_channel_close"))
}

// ---------------------------------------------------------------------------
// EDUCATIONAL NOTE: Packet Receive Handler
// ---------------------------------------------------------------------------
// This runs on Chain B when Chain A sends a packet.
#[cfg_attr(not(feature = "library"), entry_point)]
pub fn ibc_packet_receive(
    deps: DepsMut,
    _env: Env,
    msg: IbcPacketReceiveMsg,
) -> Result<IbcReceiveResponse, ContractError> {
    // The relayer just gave us raw bytes. Let's try to convert them back into
    // our predefined `IbcMonitorPacket` Rust struct.
    let packet: IbcMonitorPacket = from_json(&msg.packet.data)?;

    match packet {
        IbcMonitorPacket::Ping { message } => {
            // We mutably load state to increment the "received" counter
            let mut config = CONFIG.load(deps.storage)?;
            config.packets_received += 1;
            CONFIG.save(deps.storage, &config)?;

            // We must return a cryptographic "Acknowledgement" back over the channel.
            // We just return the string "ack" encoded as JSON, but we can also
            // embed data back into the acknowledgement!
            let ack = cosmwasm_std::to_json_binary("ack")?;

            Ok(IbcReceiveResponse::new()
                .set_ack(ack)
                .add_attribute("method", "ibc_packet_receive")
                .add_attribute("ping_message", message))
        }
    }
}

// ---------------------------------------------------------------------------
// EDUCATIONAL NOTE: Packet Acknowledgment Handler
// ---------------------------------------------------------------------------
// This runs on Chain A when Chain B responds to the packet.
#[cfg_attr(not(feature = "library"), entry_point)]
pub fn ibc_packet_ack(
    _deps: DepsMut,
    _env: Env,
    _msg: IbcPacketAckMsg,
) -> StdResult<IbcBasicResponse> {
    // The message successfully landed on the counterparty.
    Ok(IbcBasicResponse::new().add_attribute("method", "ibc_packet_ack"))
}

#[cfg_attr(not(feature = "library"), entry_point)]
pub fn ibc_packet_timeout(
    _deps: DepsMut,
    _env: Env,
    _msg: IbcPacketTimeoutMsg,
) -> StdResult<IbcBasicResponse> {
    // We could retry send or decrement a sent counter here.
    Ok(IbcBasicResponse::new().add_attribute("method", "ibc_packet_timeout"))
}
