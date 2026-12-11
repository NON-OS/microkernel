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

//! A built Sphinx packet wrapped as a MixPacket, sealed in a ForwardSphinx
//! frame for the gateway, and waited for on its way back.

use rand::RngCore;
use tungstenite::{stream::MaybeTlsStream, Message};

use crate::crypto;

use super::live_wire::LiveWire;

/// Wrap a Sphinx packet for the gateway, send it, and wait for it to return.
///
/// Whoever built the packet, everything from here on is identical, so the two
/// runs differ in exactly one thing: which implementation wrote the bytes.
pub(super) fn send_and_wait(
    wire: &mut LiveWire,
    shared: &[u8; 32],
    first_hop: &[u8; 32],
    bytes: &[u8],
) {
    // The gateway is handed a MixPacket, not a bare Sphinx packet: it needs to
    // know which mix to forward to, and the first hop is deliberately absent
    // from the header. v1 layout is packet_type, next hop, then the packet;
    // v2 names the sphinx key rotation between the two, so a node holding two
    // active keys knows which one the packet was built against instead of
    // having to assume the current one.
    let v2 = std::env::var("NONOS_V2").ok();
    let mut mix_packet = vec![0u8]; // PacketType::Mix
    if let Some(rotation) = v2.as_deref() {
        mix_packet.push(rotation.parse::<u8>().unwrap_or(0));
    }
    mix_packet.extend_from_slice(&first_hop[..7]); // next hop, unpadded
    mix_packet.extend_from_slice(bytes);
    println!(
        "mix packet: {} bytes (1 type + 7 next hop + {} sphinx)",
        mix_packet.len(),
        bytes.len()
    );
    let bytes = mix_packet;

    // ForwardSphinx frame: kind, encrypted flag, nonce, sealed body
    let mut nonce = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut nonce);
    let sealed = crypto::gcm_siv::seal(shared, &nonce, &[], &bytes);
    let kind = if v2.is_some() { 2u8 } else { 1u8 };
    let mut frame = vec![kind, 1u8];
    frame.extend_from_slice(&nonce);
    frame.extend_from_slice(&sealed);
    println!("-> ForwardSphinx frame, {} bytes", frame.len());
    wire.0.send(Message::Binary(frame)).expect("send packet");

    println!("waiting for the mixnet to hand it back (20s)...");
    // Without a deadline a silent drop is indistinguishable from a slow route.
    if let MaybeTlsStream::Plain(t) = wire.0.get_mut() {
        let _ = t.set_read_timeout(Some(std::time::Duration::from_secs(20)));
    }
    // A read that times out is the normal state of a link with nothing on it
    // yet, so the wait is bounded by the clock rather than by a read count.
    let until = std::time::Instant::now() + std::time::Duration::from_secs(30);
    if let MaybeTlsStream::Plain(t) = wire.0.get_mut() {
        let _ = t.set_read_timeout(Some(std::time::Duration::from_secs(2)));
    }
    while std::time::Instant::now() < until {
        match wire.0.read() {
            Ok(Message::Binary(b)) => {
                println!("<- binary frame, {} bytes, kind {}", b.len(), b[0]);
                if b[0] == 1 {
                    println!("\n*** SPHINX PACKET COMPLETED THE MIXNET ROUND TRIP ***");
                    return;
                }
            }
            Ok(Message::Text(t)) => println!("<- text {}", &t[..160.min(t.len())]),
            Ok(_) => continue,
            Err(tungstenite::Error::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(e) => {
                println!("read ended: {}", e);
                break;
            }
        }
    }
    println!("\nno packet came back");
}
