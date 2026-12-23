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

//! Client for net.udp: bind, unbind, send, recv and the readiness poll of a
//! bound port.

use alloc::vec;

use super::envelope::{call, exchange, Failed};

const MAGIC: u32 = 0x4E55_4450;
const BIND: u16 = 2;
const UNBIND: u16 = 3;
const SEND: u16 = 4;
const RECV: u16 = 5;
const POLL: u16 = 6;

/// net.udp refusing a BIND because the chosen network is not Direct: a bound
/// port takes datagrams in from anyone, in the clear (net.core
/// udp/route_gate.rs). Every port meets the same answer.
pub const E_REFUSED: u16 = 15;

/// The refusal is handed back whole, so E_REFUSED is told apart from a
/// net.udp that did not answer.
pub fn bind(port: u32, local: u16) -> Result<(), Failed> {
    exchange(port, MAGIC, BIND, &local.to_le_bytes(), &mut [], 0).map(|_| ())
}

pub fn unbind(port: u32, local: u16) -> Result<(), u16> {
    call(port, MAGIC, UNBIND, &local.to_le_bytes(), &mut []).map(|_| ())
}

pub fn send(port: u32, local: u16, dst: [u8; 4], dst_port: u16, payload: &[u8]) -> Result<(), u16> {
    let mut body = vec![0u8; 8 + payload.len()];
    body[0..2].copy_from_slice(&local.to_le_bytes());
    body[2..6].copy_from_slice(&dst);
    body[6..8].copy_from_slice(&dst_port.to_le_bytes());
    body[8..].copy_from_slice(payload);
    call(port, MAGIC, SEND, &body, &mut []).map(|_| ())
}

pub fn recv(port: u32, local: u16, out: &mut [u8]) -> Result<usize, u16> {
    call(port, MAGIC, RECV, &local.to_le_bytes(), out)
}

/// the readiness bits of the net.core for the bound `local` port, without taking a
/// datagram: bit0 one is waiting, bit1 a send would be queued.
pub fn poll(port: u32, local: u16) -> Result<u8, u16> {
    let mut out = [0u8; 1];
    if call(port, MAGIC, POLL, &local.to_le_bytes(), &mut out)? != 1 {
        return Err(4);
    }
    Ok(out[0])
}
