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

//! Client for net.tcp: listen, connect (9 s limit), accept, recv, close and
//! shutdown; `read` tells an empty queue from the FIN of the peer by the TCP state.

use super::envelope::{call, call_t};

const MAGIC: u32 = 0x4E54_4350;
const CONNECT_TIMEOUT_MS: u64 = 9000;
const LISTEN: u16 = 2;
const CONNECT: u16 = 3;
const ACCEPT: u16 = 4;
const RECV: u16 = 6;
const CLOSE: u16 = 7;
const SHUTDOWN: u16 = 8;

/// net.tcp refusing a connect because the chosen network does not let this
/// caller open it (net.core listeners/gate.rs). A call that went unanswered
/// reads as 15 (envelope.rs), never as this.
pub const E_REFUSED: u16 = 14;

pub fn listen(port: u32, local: u16) -> Result<u32, u16> {
    call_handle(port, LISTEN, &local.to_le_bytes())
}

pub fn connect(port: u32, dst: [u8; 4], dst_port: u16) -> Result<u32, u16> {
    let mut body = [0u8; 6];
    body[0..4].copy_from_slice(&dst);
    body[4..6].copy_from_slice(&dst_port.to_le_bytes());
    let mut out = [0u8; 4];
    if call_t(port, MAGIC, CONNECT, &body, &mut out, CONNECT_TIMEOUT_MS)? != 4 {
        return Err(4);
    }
    Ok(u32::from_le_bytes(out))
}

/// A connection off a listener, and its peer when net.core names it.
pub fn accept(port: u32, handle: u32) -> Result<(u32, Option<crate::protocol::Peer>), u16> {
    let mut out = [0u8; 10];
    let n = call(port, MAGIC, ACCEPT, &handle.to_le_bytes(), &mut out)?;
    crate::protocol::read_accept(&out[..n.min(out.len())]).ok_or(4)
}

pub use super::tcp_send::offer;

pub fn recv(port: u32, handle: u32, out: &mut [u8]) -> Result<usize, u16> {
    // State how much can be held. A read takes bytes out of the socket, so
    // whatever net.tcp sends back that does not fit here is lost rather than
    // kept for the next call.
    let mut body = [0u8; 8];
    body[0..4].copy_from_slice(&handle.to_le_bytes());
    body[4..8].copy_from_slice(&(out.len() as u32).to_le_bytes());
    call(port, MAGIC, RECV, &body, out)
}

/// What a stream read found.
pub enum Read {
    /// Bytes, at least one.
    Bytes(usize),
    /// Nothing queued, and the connection is still open.
    Nothing,
    /// Nothing queued, and the peer has sent its FIN: the end of the stream.
    End,
}

/// A stream read that tells "nothing yet" from "the peer has finished".
/// net.tcp answers an empty queue the same way in both cases, so an empty
/// read asks for the state of the connection. Once the FIN of the peer is in, no more
/// data can arrive, but some may have been queued with it between the two
/// calls, so the queue is read once more before the end is reported.
pub fn read(port: u32, handle: u32, out: &mut [u8]) -> Result<Read, u16> {
    match recv(port, handle, out) {
        Ok(n) if n > 0 => return Ok(Read::Bytes(n)),
        Ok(_) | Err(TCP_RX_EMPTY) => {}
        Err(e) => return Err(e),
    }
    if !peer_finished(state(port, handle)?) {
        return Ok(Read::Nothing);
    }
    match recv(port, handle, out) {
        Ok(n) if n > 0 => Ok(Read::Bytes(n)),
        Ok(_) | Err(TCP_RX_EMPTY) => Ok(Read::End),
        Err(e) => Err(e),
    }
}

/// the errno of net.tcp for a read that found its queue empty.
const TCP_RX_EMPTY: u16 = 11;

/// The net.tcp states reached only after the FIN of the peer: CloseWait (4),
/// Closing (7), TimeWait (8) and LastAck (9).
fn peer_finished(state: u8) -> bool {
    matches!(state, 4 | 7 | 8 | 9)
}

pub fn close(port: u32, handle: u32) -> Result<(), u16> {
    call(port, MAGIC, CLOSE, &handle.to_le_bytes(), &mut []).map(|_| ())
}

/// Send FIN after what was written, keeping the connection to read: op 8,
/// which net.core and the split stack both serve.
pub fn shutdown(port: u32, handle: u32) -> Result<(), u16> {
    call(port, MAGIC, SHUTDOWN, &handle.to_le_bytes(), &mut []).map(|_| ())
}

pub use super::tcp_status::{poll, state};

fn call_handle(port: u32, op: u16, body: &[u8]) -> Result<u32, u16> {
    let mut out = [0u8; 4];
    if call(port, MAGIC, op, body, &mut out)? != 4 {
        return Err(4);
    }
    Ok(u32::from_le_bytes(out))
}
