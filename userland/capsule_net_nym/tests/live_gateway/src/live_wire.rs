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

//! The handshake Wire over a real websocket, and the bandwidth claim
//! sent on it once the gateway has accepted the registration.

use std::net::TcpStream;
use tungstenite::{stream::MaybeTlsStream, Message, WebSocket};

use crate::gateway_client::handshake::wire::{HandshakeError, Wire};

/// The committed `Wire` trait, implemented over a real socket.
pub(super) struct LiveWire(pub(super) WebSocket<MaybeTlsStream<TcpStream>>);

impl Wire for LiveWire {
    fn send_text(&mut self, text: &str) -> Result<(), HandshakeError> {
        self.0.send(Message::Text(text.to_string())).map_err(|_| HandshakeError::Transport)
    }
    fn recv_text(&mut self) -> Result<Vec<u8>, HandshakeError> {
        loop {
            match self.0.read().map_err(|_| HandshakeError::Transport)? {
                Message::Text(t) => return Ok(t.into_bytes()),
                Message::Binary(b) => return Ok(b),
                _ => continue,
            }
        }
    }
}

/// Ask the gateway for allowance and print what it says.
///
/// A gateway prices every packet before it forwards it and drops one it has
/// no credit for, so whatever comes back here decides whether anything sent
/// afterwards can leave at all.
pub(super) fn claim_bandwidth(wire: &mut LiveWire) {
    let claim = "{\"type\":\"claimFreeTestnetBandwidth\"}";
    println!("-> {}", claim);
    if wire.0.send(Message::Text(claim.to_string())).is_err() {
        println!("claim could not be sent");
        return;
    }
    if let MaybeTlsStream::Plain(t) = wire.0.get_mut() {
        let _ = t.set_read_timeout(Some(std::time::Duration::from_secs(5)));
    }
    for _ in 0..3 {
        match wire.0.read() {
            Ok(Message::Text(t)) => println!("<- {}", &t[..240.min(t.len())]),
            Ok(Message::Binary(b)) => println!("<- binary {} bytes", b.len()),
            Ok(_) => continue,
            Err(_) => break,
        }
    }
}
