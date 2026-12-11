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

//! net.sockets, as the sockets of the C library speak it
//! (nonos_musl/overlay/src/nonos/sock.c): nonos_socket has no listener,
//! and the loopback figures need one. A refusal is net.sockets' own status
//! (capsule_net_sockets/src/protocol/errno.rs), so a caller can tell an
//! empty queue from a refused connect.

use alloc::vec;

use nonos_libc::ipc_call;

const MAGIC: u32 = 0x4E53_4B54;
pub(crate) const HDR: usize = 20;
const OP_SOCKET: u16 = 2;
const OP_BIND: u16 = 3;
const OP_LISTEN: u16 = 4;
const OP_ACCEPT: u16 = 5;
const OP_CONNECT: u16 = 6;
const OP_SEND: u16 = 7;
pub(crate) const OP_RECV: u16 = 8;
const OP_CLOSE: u16 = 9;

/// The most one send carries, and one read returns (SK_MAX_SEND, RECV_MAX).
pub const SEND_MAX: usize = 1536;
pub const RECV_MAX: usize = 32 * 1024;
/// Nothing queued yet on an open stream.
pub const RX_EMPTY: u16 = 18;
/// No reply at all, or one this does not read as net.sockets'.
pub const NO_REPLY: u16 = 0xFFFF;
/// A connect waits for its handshake: The user network answers of QEMU at once
/// when the host port is open or closed.
const CONNECT_MS: u64 = 9_000;
pub(crate) const CALL_MS: u64 = 2_000;

/// One request to net.sockets on `port`: the reply body length, or its status.
pub(crate) fn call(port: u32, op: u16, body: &[u8], rx: &mut [u8], ms: u64) -> Result<usize, u16> {
    let mut tx = vec![0u8; HDR + body.len()];
    tx[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    tx[4..6].copy_from_slice(&1u16.to_le_bytes());
    tx[6..8].copy_from_slice(&op.to_le_bytes());
    tx[12..16].copy_from_slice(&1u32.to_le_bytes());
    tx[16..20].copy_from_slice(&(body.len() as u32).to_le_bytes());
    tx[HDR..].copy_from_slice(body);
    let rc = ipc_call(port as u64, &tx, rx, ms);
    if rc < HDR as i64 || rx[0..4] != MAGIC.to_le_bytes() {
        return Err(NO_REPLY);
    }
    match u16::from_le_bytes([rx[8], rx[9]]) {
        0 => Ok(rc as usize - HDR),
        errno => Err(errno),
    }
}

fn handle_reply(port: u32, op: u16, body: &[u8]) -> Result<u32, u16> {
    let mut rx = [0u8; HDR + 4];
    let n = call(port, op, body, &mut rx, CALL_MS)?;
    if n < 4 {
        return Err(NO_REPLY);
    }
    Ok(u32::from_le_bytes([rx[20], rx[21], rx[22], rx[23]]))
}

/// A new IPv4 stream the handle of the socket.
pub fn stream(port: u32) -> Result<u32, u16> {
    handle_reply(port, OP_SOCKET, &[4, 0, 1, 0])
}

fn addressed(port: u32, op: u16, h: u32, ip: [u8; 4], to: u16, ms: u64) -> Result<(), u16> {
    let mut body = [0u8; 10];
    body[0..4].copy_from_slice(&h.to_le_bytes());
    body[4..8].copy_from_slice(&ip);
    body[8..10].copy_from_slice(&to.to_le_bytes());
    call(port, op, &body, &mut [0u8; HDR], ms).map(|_| ())
}

pub fn bind(port: u32, h: u32, ip: [u8; 4], local: u16) -> Result<(), u16> {
    addressed(port, OP_BIND, h, ip, local, CALL_MS)
}

pub fn connect(port: u32, h: u32, ip: [u8; 4], remote: u16) -> Result<(), u16> {
    addressed(port, OP_CONNECT, h, ip, remote, CONNECT_MS)
}

pub fn listen(port: u32, h: u32) -> Result<(), u16> {
    call(port, OP_LISTEN, &h.to_le_bytes(), &mut [0u8; HDR], CALL_MS).map(|_| ())
}

pub fn accept(port: u32, h: u32) -> Result<u32, u16> {
    handle_reply(port, OP_ACCEPT, &h.to_le_bytes())
}

pub fn close(port: u32, h: u32) {
    let _ = call(port, OP_CLOSE, &h.to_le_bytes(), &mut [0u8; HDR], CALL_MS);
}

/// Send at most SEND_MAX bytes of `data`; how many went.
pub fn send(port: u32, h: u32, data: &[u8]) -> Result<usize, u16> {
    let take = data.len().min(SEND_MAX);
    let mut body = vec![0u8; 4 + take];
    body[0..4].copy_from_slice(&h.to_le_bytes());
    body[4..].copy_from_slice(&data[..take]);
    call(port, OP_SEND, &body, &mut [0u8; HDR], CALL_MS).map(|_| take)
}
