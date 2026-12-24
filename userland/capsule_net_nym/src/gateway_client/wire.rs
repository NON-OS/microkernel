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

//! `wire`: the bytes of a gateway WebSocket session, carried inside TLS.
//!
//! The upgrade request, every frame and every reply cross the link only
//! through `send_all` and `recv` here, and those reach the socket only as
//! records of the TLS session of their stream. A stream with no session has
//! no way to the socket at all: `send_all` refuses it, so nothing the
//! WebSocket layer writes can leave in the clear. The session is opened with
//! the shared `nonos_tls` stream, its chain checked against the name of the
//! gateway at the time of the RTC, as the directory fetch checks its own.
//!
//! Not a WebSocket implementation and not a TLS one: it only holds which
//! session belongs to which stream, and the plaintext read but not yet taken.

extern crate alloc;

use alloc::vec::Vec;
use nonos_tls::stream::{connect, Stream};
use nonos_tls::{rtc_now, Io, SessionError};
use spin::Mutex;

use crate::protocol::E_GATEWAY_PROTO;
use crate::tcp_client;

struct Session {
    stream: u32,
    tls: Stream,
    held: Vec<u8>,
}

static SESSIONS: Mutex<Vec<Session>> = Mutex::new(Vec::new());

/// The socket under one session, as the byte stream TLS drives.
struct Socket {
    tcp_port: u32,
    stream: u32,
}

impl Io for Socket {
    fn write_all(&mut self, data: &[u8]) -> Result<(), SessionError> {
        tcp_client::send_all(self.tcp_port, self.stream, data).map_err(|_| SessionError::Io)
    }

    fn read(&mut self, into: &mut [u8]) -> Result<usize, SessionError> {
        tcp_client::recv(self.tcp_port, self.stream, into).map_err(|_| SessionError::Io)
    }
}

/// Open TLS to `host` over an established stream, before anything else is
/// written on it. A chain that does not verify for `host` ends it here, and
/// the caller is told why (establish.rs says it in words).
pub fn open(tcp_port: u32, stream: u32, host: &[u8]) -> Result<(), SessionError> {
    let tls = connect(&mut Socket { tcp_port, stream }, host, rtc_now())?;
    let mut sessions = SESSIONS.lock();
    sessions.retain(|s| s.stream != stream);
    sessions.push(Session { stream, tls, held: Vec::new() });
    Ok(())
}

/// Send `bytes` as records of the session of `stream`; refused without one.
pub fn send_all(tcp_port: u32, stream: u32, bytes: &[u8]) -> Result<(), u16> {
    let mut sessions = SESSIONS.lock();
    let session = sessions.iter_mut().find(|s| s.stream == stream).ok_or(E_GATEWAY_PROTO)?;
    session.tls.write_all(&mut Socket { tcp_port, stream }, bytes).map_err(|_| E_GATEWAY_PROTO)
}

/// Plaintext of the session into `out`: zero when nothing has arrived yet, an
/// error once the peer has ended the session and everything read was taken.
pub fn recv(tcp_port: u32, stream: u32, out: &mut [u8]) -> Result<usize, u16> {
    let mut sessions = SESSIONS.lock();
    let session = sessions.iter_mut().find(|s| s.stream == stream).ok_or(E_GATEWAY_PROTO)?;
    if session.held.is_empty() {
        session.held =
            session.tls.read(&mut Socket { tcp_port, stream }).map_err(|_| E_GATEWAY_PROTO)?;
        if session.held.is_empty() && session.tls.is_done() {
            return Err(E_GATEWAY_PROTO);
        }
    }
    let n = out.len().min(session.held.len());
    out[..n].copy_from_slice(&session.held[..n]);
    session.held.drain(..n);
    Ok(n)
}

/// Forget the session of `stream`, once its socket is closed or abandoned.
pub fn close(stream: u32) {
    SESSIONS.lock().retain(|s| s.stream != stream);
}
