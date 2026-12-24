// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! `establish`: wait for the TCP connection, open TLS to the name of the gateway,
//! upgrade to WebSocket inside it, register for a shared key when the gateway
//! identity is known, then claim free bandwidth.

use super::ws;
use crate::protocol::E_GATEWAY_PROTO;
use crate::state::{Gateway, Transport};
use crate::tcp_client;

/// Take a connected socket up to a registered mixnet session.
///
/// The TLS hello is the first thing written, and `net.tcp` refuses a write
/// while the socket is still SYN-SENT, so the handshake has to be up before
/// it goes out. A WebSocket gateway with no TLS entry is refused before any
/// byte is written: there is no WebSocket in the clear to fall back to.
pub fn establish(tcp_port: u32, gateway: &mut Gateway) -> Result<(), u16> {
    tcp_client::wait_established(tcp_port, gateway.stream)
        .inspect_err(|e| super::trace::fail(b"connect", *e))?;
    if gateway.transport != Transport::WebSocket {
        return Ok(());
    }
    let tls = gateway.tls.ok_or(E_GATEWAY_PROTO)?;
    if let Some(why) = crate::directory_sync::clock::refusal(nonos_tls::rtc_now()) {
        crate::trace::say_text(b"gateway link refused:", why);
        return Err(E_GATEWAY_PROTO);
    }
    super::wire::open(tcp_port, gateway.stream, tls.host()).map_err(|why| {
        let stage = crate::directory_sync::https_stage::of(&why);
        if let Some(words) = crate::directory_sync::tls_words::why(stage, false) {
            crate::trace::say_text(b"gateway link refused:", words);
        }
        super::trace::fail(b"tls", E_GATEWAY_PROTO);
        E_GATEWAY_PROTO
    })?;
    ws::handshake(tcp_port, *gateway).map_err(|e| {
        super::trace::fail(b"upgrade", e);
        E_GATEWAY_PROTO
    })?;
    if gateway.identity == [0u8; 32] {
        return Ok(());
    }
    let mut key = super::register::register(tcp_port, gateway)
        .inspect_err(|e| super::trace::fail(b"register", *e))?;
    crate::state::set_gateway_shared_key(gateway.link(), &key);
    crate::crypto::wipe::wipe(&mut key);
    // Without allowance the gateway prices a correct packet and refuses it,
    // which reads as a protocol fault rather than a billing one.
    let _ = super::bandwidth::claim_free_bandwidth(tcp_port, gateway.stream);
    Ok(())
}
