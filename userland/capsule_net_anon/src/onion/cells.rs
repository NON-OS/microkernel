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

//! The relay messages a client sends and reads to reach an onion service
//! (Tor hs_cell.c and src/trunnel/hs/*.trunnel).

extern crate alloc;

use alloc::vec::Vec;

pub use super::introduce1::introduce1;

/* Relay commands, or.h. */
pub const RELAY_BEGIN_DIR: u8 = 13;
pub const RELAY_ESTABLISH_RENDEZVOUS: u8 = 33;
pub const RELAY_INTRODUCE1: u8 = 34;
pub const RELAY_RENDEZVOUS2: u8 = 37;
pub const RELAY_RENDEZVOUS_ESTABLISHED: u8 = 39;
pub const RELAY_INTRODUCE_ACK: u8 = 40;

pub const COOKIE_BYTES: usize = 20;

/// The status INTRODUCE_ACK carries: 0 is success, anything else is the
/// introduction point's reason for not passing the request on.
pub fn introduce_ack(body: &[u8]) -> Option<u16> {
    let status = u16::from_be_bytes([*body.first()?, *body.get(1)?]);
    /* Then the extension count and extensions, which carry nothing a
     * client acts on; a body too short to hold the count is malformed. */
    body.get(2)?;
    Some(status)
}

/// The handshake of RENDEZVOUS2: the service Y and its auth MAC.
pub fn rendezvous2(body: &[u8]) -> Option<([u8; 32], [u8; 32])> {
    if body.len() < 64 {
        return None;
    }
    Some((body[..32].try_into().ok()?, body[32..64].try_into().ok()?))
}

/// The link specifiers for a relay, count first: IPv4 and port, RSA
/// identity, Ed25519 identity. The same three EXTEND2 carries.
pub fn link_specifiers(address: [u8; 4], port: u16, rsa: &[u8; 20], ed: &[u8; 32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(1 + 8 + 22 + 34);
    out.push(3);
    out.extend_from_slice(&[0, 6]);
    out.extend_from_slice(&address);
    out.extend_from_slice(&port.to_be_bytes());
    out.extend_from_slice(&[2, 20]);
    out.extend_from_slice(rsa);
    out.extend_from_slice(&[3, 32]);
    out.extend_from_slice(ed);
    out
}

/// Whether a relay command is one of the replies a lookup waits for.
pub fn is_onion_reply(command: u8) -> bool {
    matches!(command, RELAY_RENDEZVOUS_ESTABLISHED | RELAY_INTRODUCE_ACK | RELAY_RENDEZVOUS2)
}

/// The BEGIN body for a stream to an onion service: an empty host, the
/// port, and no flags, as connection_ap_handshake_send_begin writes it for a
/// rendezvous circuit.
pub fn begin_onion(port: u16) -> Vec<u8> {
    let mut out = Vec::with_capacity(8);
    out.push(b':');
    let mut digits = [0u8; 5];
    let mut left = port;
    let mut count = 0usize;
    loop {
        digits[count] = b'0' + (left % 10) as u8;
        left /= 10;
        count += 1;
        if left == 0 {
            break;
        }
    }
    out.extend(digits[..count].iter().rev());
    out.push(0);
    out
}
