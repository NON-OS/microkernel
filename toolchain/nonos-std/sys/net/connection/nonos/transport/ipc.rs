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

// The request/reply call to a net service: resolve the service port (MSVL),
// frame magic+op+body, send it with MICL under a caller-chosen deadline, map
// a lapsed deadline to TimedOut, and check the reply status. `sk`/`sk_timed`
// are the net.sockets shorthands (unbounded, and with a timeout).

use super::consts::{
    BODY, ERRNO_TIMEDOUT, OP_ACCEPT, OP_BIND, OP_CONNECT, OP_LISTEN, OP_POLL, OP_RECV, OP_SEND,
    SK_MAGIC, SK_NAME,
};
use super::err::err;
use super::syscall::{sys5, sys6, tag4};
use crate::io;
use crate::vec::Vec;

pub(crate) fn ipc(
    service: &[u8],
    magic: u32,
    op: u16,
    body: &[u8],
    reply_cap: usize,
    timeout_ms: u64,
) -> io::Result<Vec<u8>> {
    match ipc_raw(service, magic, op, body, reply_cap, timeout_ms)? {
        (0, rx) => Ok(rx),
        (status, _) if service == SK_NAME => Err(status_error(op, status)),
        (status, _) => Err(dns_error(status)),
    }
}

/// net.dns statuses, as the C library maps them (abi/services.toml).
fn dns_error(status: u16) -> io::Error {
    use io::ErrorKind::*;
    match status {
        7 | 9 => io::Error::new(NotFound, "no such host"),
        6 | 8 => io::Error::new(TimedOut, "the name could not be resolved now; try again"),
        _ => io::Error::new(Other, "net.dns refused the request"),
    }
}

/// One call, answering the reply's status with it; 0 is success.
fn ipc_raw(
    service: &[u8],
    magic: u32,
    op: u16,
    body: &[u8],
    reply_cap: usize,
    timeout_ms: u64,
) -> io::Result<(u16, Vec<u8>)> {
    let mut port = 0u32;
    let mut owner = 0u32;
    let rc = unsafe {
        sys5(
            tag4(b"MSVL"),
            service.as_ptr() as u64,
            service.len() as u64,
            &mut port as *mut u32 as u64,
            &mut owner as *mut u32 as u64,
            0,
        )
    };
    if rc != 0 {
        return Err(err("net service unavailable"));
    }
    let mut tx = Vec::with_capacity(BODY + body.len());
    tx.extend_from_slice(&magic.to_le_bytes());
    tx.extend_from_slice(&1u16.to_le_bytes());
    tx.extend_from_slice(&op.to_le_bytes());
    tx.extend_from_slice(&0u32.to_le_bytes());
    tx.extend_from_slice(&0u32.to_le_bytes());
    tx.extend_from_slice(&(body.len() as u32).to_le_bytes());
    tx.extend_from_slice(body);
    let mut rx = crate::vec![0u8; BODY + reply_cap];
    let n = unsafe {
        sys6(
            tag4(b"MICL"),
            port as u64,
            tx.as_ptr() as u64,
            tx.len() as u64,
            rx.as_mut_ptr() as u64,
            rx.len() as u64,
            timeout_ms,
        )
    };
    if n == ERRNO_TIMEDOUT {
        return Err(io::Error::from(io::ErrorKind::TimedOut));
    }
    if n < BODY as i64 {
        return Err(err("net ipc failed"));
    }
    let status = u16::from_le_bytes([rx[8], rx[9]]);
    rx.truncate(n as usize);
    Ok((status, rx))
}

/// What a net.sockets status means, as an ErrorKind and a word. One table,
/// shared with the C library (abi/services.toml). E_NO_TRANSPORT (6) is folded
/// together in the service from several causes, so its meaning depends on the
/// call that met it.
pub(crate) fn status_error(op: u16, status: u16) -> io::Error {
    use io::ErrorKind::*;
    let (kind, what) = match status {
        1..=3 => (Other, "net.sockets did not understand the request"),
        4 => (InvalidInput, "request of the wrong length"),
        5 => (InvalidInput, "no such socket"),
        6 => match op {
            OP_CONNECT => (NotConnected, "the connection was not established (refused, reset or timed out)"),
            OP_BIND | OP_LISTEN => (AddrInUse, "the address is in use"),
            OP_ACCEPT => (ConnectionAborted, "the connection was lost before it was accepted"),
            OP_SEND => (BrokenPipe, "the connection is gone"),
            OP_RECV => (ConnectionReset, "the connection is gone"),
            OP_POLL => (NotConnected, "the connection is gone"),
            _ => (Other, "no transport for the socket"),
        },
        7 => (QuotaExceeded, "the socket table is full"),
        8 => (Unsupported, "address family not supported"),
        9 => (Unsupported, "socket type not supported"),
        10 => (InvalidInput, "the socket is not bound"),
        12 => (NotConnected, "the socket is not connected"),
        13 => (InvalidInput, "the socket is already bound"),
        14 => (AddrNotAvailable, "the address is not available"),
        15 => (PermissionDenied, "the name is refused"),
        16 => (HostUnreachable, "no DNS service to resolve the name"),
        18 => (ConnectionRefused, "the peer refused the connection"),
        19 => (TimedOut, "the connection was not established in time"),
        _ => (Other, "net.sockets refused the request"),
    };
    io::Error::new(kind, what)
}

/// `sk_timed` that hands back a refusal's status instead of an error, for the
/// callers that act on the status itself.
pub(crate) fn sk_status(op: u16, body: &[u8], cap: usize, timeout_ms: u64) -> io::Result<Result<Vec<u8>, u16>> {
    match ipc_raw(SK_NAME, SK_MAGIC, op, body, cap, timeout_ms)? {
        (0, rx) => Ok(Ok(rx)),
        (status, _) => Ok(Err(status)),
    }
}

pub(crate) fn sk(op: u16, body: &[u8], cap: usize) -> io::Result<Vec<u8>> {
    ipc(SK_NAME, SK_MAGIC, op, body, cap, 0)
}

// Like `sk`, but with a caller-chosen deadline for the recv/send paths that
// carry a socket timeout or nonblocking mode.
pub(crate) fn sk_timed(op: u16, body: &[u8], cap: usize, timeout_ms: u64) -> io::Result<Vec<u8>> {
    ipc(SK_NAME, SK_MAGIC, op, body, cap, timeout_ms)
}
