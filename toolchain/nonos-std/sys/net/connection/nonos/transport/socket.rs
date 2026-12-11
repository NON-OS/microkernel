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

// Socket primitives over net.sockets: open a socket of a given kind, send a
// bounded payload on a handle, receive into the buffer of a caller, and close it. The stream and datagram
// types build their operations on these.

use super::consts::{BODY, MAX_PAYLOAD, OP_CLOSE, OP_POLL, OP_RECV, OP_SEND, OP_SOCKET};
use super::err::read_u32;
use super::ipc::{sk, sk_status, sk_timed, status_error};
use crate::io;
use crate::time::{Duration, Instant};
use crate::sync::Mutex;
use crate::sync::atomic::{AtomicU32, Ordering::Relaxed};
use crate::vec::Vec;

pub(crate) fn open_socket(kind: u16) -> io::Result<u32> {
    let mut body = [0u8; 4];
    body[0..2].copy_from_slice(&4u16.to_le_bytes());
    body[2..4].copy_from_slice(&kind.to_le_bytes());
    Ok(read_u32(&sk(OP_SOCKET, &body, 8)?, BODY))
}

/// `send_on` waiting `timeout_ms` (0 for no bound).
pub(crate) fn send_timed(handle: u32, buf: &[u8], timeout_ms: u64) -> io::Result<usize> {
    let n = buf.len().min(MAX_PAYLOAD);
    let mut body = Vec::with_capacity(4 + n);
    body.extend_from_slice(&handle.to_le_bytes());
    body.extend_from_slice(&buf[..n]);
    sk_timed(OP_SEND, &body, 0, timeout_ms)?;
    Ok(n)
}



// The most one read is handed (capsule_net_sockets recv_cap.rs RECV_MAX).
pub(crate) const RECV_MAX: usize = 32 * 1024;

static NEXT_READ: AtomicU32 = AtomicU32::new(1);

// Per handle: the number of a read whose answer never arrived and what it
// asked for, and bytes a repeat handed back past what the caller could take.
struct Owed {
    handle: u32,
    seq: u32,
    want: usize,
    surplus: Vec<u8>,
}

static OWED: Mutex<Vec<Owed>> = Mutex::new(Vec::new());

/// One read of `handle` into `buf`, waiting `timeout_ms` (0 for no bound).
///
/// Each read states how much it can take, so the service never hands it more
/// than fits: without that the service sent up to 1536 bytes and whatever
/// the buffer of the caller could not hold was lost. Each read is numbered: the
/// service takes bytes out of the socket before its answer arrives, and an
/// answer the caller has stopped waiting for is dropped, so a read that
/// lapsed (a nonblocking one does, every millisecond) asks again by the same
/// number on its next turn and the service hands the same bytes back.
///
/// net.sockets answers a read with nothing to give at once, with
/// E_NO_TRANSPORT (6) or E_RX_EMPTY (18), not by waiting. So a read waits
/// here: until data comes, its deadline lapses (TimedOut), or, for a stream,
/// OP_POLL says the peer has finished (end of stream, Ok(0)). A reset reads
/// as nothing yet until net.sockets reports one; a datagram socket has no
/// poll and waits for data or its deadline.
pub(crate) fn recv_numbered(handle: u32, buf: &mut [u8], timeout_ms: u64, stream: bool) -> io::Result<usize> {
    if buf.is_empty() {
        return Ok(0);
    }
    let owed = {
        let mut all = OWED.lock().unwrap_or_else(|e| e.into_inner());
        all.iter().position(|o| o.handle == handle).map(|at| all.swap_remove(at))
    };
    if let Some(mut o) = owed {
        if !o.surplus.is_empty() {
            let n = o.surplus.len().min(buf.len());
            buf[..n].copy_from_slice(&o.surplus[..n]);
            o.surplus.drain(..n);
            if !o.surplus.is_empty() {
                OWED.lock().unwrap_or_else(|e| e.into_inner()).push(o);
            }
            return Ok(n);
        }
        return answer(handle, buf, o.seq, o.want, timeout_ms, stream);
    }
    let seq = loop {
        let s = NEXT_READ.fetch_add(1, Relaxed);
        if s != 0 {
            break s;
        }
    };
    answer(handle, buf, seq, buf.len().min(RECV_MAX), timeout_ms, stream)
}

// The statuses a read with nothing to give yet is answered with.
const E_NO_TRANSPORT: u16 = 6;
const E_RX_EMPTY: u16 = 18;
// The bit of OP_POLL for a peer that has finished, nothing left to read.
const POLL_FINISHED: u8 = 0x04;

fn answer(
    handle: u32,
    buf: &mut [u8],
    seq: u32,
    want: usize,
    timeout_ms: u64,
    stream: bool,
) -> io::Result<usize> {
    let mut body = [0u8; 12];
    body[0..4].copy_from_slice(&handle.to_le_bytes());
    body[4..8].copy_from_slice(&seq.to_le_bytes());
    body[8..12].copy_from_slice(&(want as u32).to_le_bytes());
    let deadline = (timeout_ms != 0).then(|| Instant::now() + Duration::from_millis(timeout_ms));
    // Until net.sockets can wake a reader (the readiness design), a read with
    // nothing yet asks again, 1 ms apart at first and 10 ms at most.
    let mut nap = 1u64;
    let reply = loop {
        let left = match deadline {
            Some(d) => match d.checked_duration_since(Instant::now()) {
                Some(left) if !left.is_zero() => left.as_millis().max(1) as u64,
                _ => break Err(io::Error::from(io::ErrorKind::TimedOut)),
            },
            None => 0,
        };
        match sk_status(OP_RECV, &body, want, left) {
            Ok(Ok(rx)) if rx.len() > BODY => break Ok(rx),
            Ok(Ok(_)) | Ok(Err(E_NO_TRANSPORT | E_RX_EMPTY)) => {}
            Ok(Err(status)) => break Err(status_error(OP_RECV, status)),
            Err(e) => break Err(e),
        }
        // Nothing yet. A stream asks whether its peer has finished; an empty
        // answer stands for end of stream. A poll that fails says nothing:
        // the split network stack (capsule_net_tcp) does not serve it, so
        // the read waits on rather than call the connection gone.
        if stream {
            if let Ok(rx) = sk(OP_POLL, &handle.to_le_bytes(), 1) {
                if rx.get(BODY).is_some_and(|b| b & POLL_FINISHED != 0) {
                    break Ok(Vec::new());
                }
            }
        }
        crate::thread::sleep(Duration::from_millis(nap));
        nap = (nap * 2).min(10);
    };
    match reply {
        Ok(rx) if rx.len() <= BODY => Ok(0),
        Ok(rx) => {
            let data = rx.get(BODY..).unwrap_or(&[]);
            let n = data.len().min(buf.len());
            buf[..n].copy_from_slice(&data[..n]);
            if data.len() > n {
                // Only a repeat of a longer read can bring more than this
                // caller asked for; the rest is that of the next read.
                let o = Owed { handle, seq, want, surplus: data[n..].to_vec() };
                OWED.lock().unwrap_or_else(|e| e.into_inner()).push(o);
            }
            Ok(n)
        }
        Err(e) if e.kind() == io::ErrorKind::TimedOut => {
            let o = Owed { handle, seq, want, surplus: Vec::new() };
            OWED.lock().unwrap_or_else(|e| e.into_inner()).push(o);
            Err(e)
        }
        Err(e) => Err(e),
    }
}

/// The number of a read of `handle` whose answer never arrived, which its
/// next read will carry; 0 when none is owed.
pub(crate) fn owed_read(handle: u32) -> u32 {
    let all = OWED.lock().unwrap_or_else(|e| e.into_inner());
    all.iter().find(|o| o.handle == handle && o.surplus.is_empty()).map_or(0, |o| o.seq)
}

/// Forget what a closed handle was owed, so a later socket given the same
/// handle starts clean.
pub(crate) fn forget_reads(handle: u32) {
    OWED.lock().unwrap_or_else(|e| e.into_inner()).retain(|o| o.handle != handle);
}

pub(crate) fn close(handle: u32) {
    forget_reads(handle);
    let _ = sk(OP_CLOSE, &handle.to_le_bytes(), 0);
}
