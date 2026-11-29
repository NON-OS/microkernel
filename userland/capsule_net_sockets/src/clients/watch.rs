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
//! The readiness hop below this service: WATCH, UNWATCH and ARM on
//! net.core's TCP and UDP services (capsule_net_core/src/watch). What is
//! watched there is rung to this service's own inbox, and this service
//! fans it out to the client threads that watch its sockets.

use super::envelope::call;

const TCP: u32 = 0x4E54_4350;
const UDP: u32 = 0x4E55_4450;
const TCP_WATCH: u16 = 11;
const TCP_UNWATCH: u16 = 12;
const TCP_ARM: u16 = 13;
const UDP_WATCH: u16 = 7;
const UDP_UNWATCH: u16 = 8;

/// WATCH a connection or listener net.tcp holds for this service: its
/// level now.
pub fn watch_tcp(port: u32, handle: u32, interest: u8, token: u64) -> Result<u8, u16> {
    let mut body = [0u8; 16];
    body[0..4].copy_from_slice(&handle.to_le_bytes());
    body[4] = interest;
    body[8..16].copy_from_slice(&token.to_le_bytes());
    level(port, TCP, TCP_WATCH, &body)
}

/// WATCH a port net.udp holds for this service: its level now.
pub fn watch_udp(port: u32, local: u16, interest: u8, token: u64) -> Result<u8, u16> {
    let mut body = [0u8; 12];
    body[0..2].copy_from_slice(&local.to_le_bytes());
    body[2] = interest;
    body[4..12].copy_from_slice(&token.to_le_bytes());
    level(port, UDP, UDP_WATCH, &body)
}

/// A WATCH, and the one-byte level it answers.
fn level(port: u32, magic: u32, op: u16, body: &[u8]) -> Result<u8, u16> {
    let mut out = [0u8; 1];
    match call(port, magic, op, body, &mut out)? {
        1 => Ok(out[0]),
        _ => Err(4),
    }
}

pub fn unwatch_tcp(port: u32, handle: u32) -> Result<(), u16> {
    call(port, TCP, TCP_UNWATCH, &handle.to_le_bytes(), &mut []).map(|_| ())
}

pub fn unwatch_udp(port: u32, local: u16) -> Result<(), u16> {
    call(port, UDP, UDP_UNWATCH, &local.to_le_bytes(), &mut []).map(|_| ())
}

/// ARM net.core's doorbell `seq` (0: whatever is owed): the doorbell its
/// reply carries, in `out`; its length.
pub fn arm(port: u32, seq: u64, out: &mut [u8]) -> Result<usize, u16> {
    call(port, TCP, TCP_ARM, &seq.to_le_bytes(), out)
}
