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

// TcpStream reads, peeks and writes. Each carries the configured deadline
// (or 1 ms when nonblocking) into the IPC call and maps a lapse to
// WouldBlock in nonblocking mode. A peek is net.sockets' PEEK, which holds
// the bytes it shows for the next read (transport/peek.rs).

use super::TcpStream;
use crate::io::{self, BorrowedCursor, IoSlice, IoSliceMut};
use crate::sys::net::connection::nonos::transport::{
    BODY, E_RX_EMPTY, MAX_PAYLOAD, OP_RECV, OP_SEND, peek, sk_answer, sk_timed, status_error,
};
use crate::time::Instant;
use crate::vec::Vec;
use core::sync::atomic::Ordering::Relaxed;

impl TcpStream {
    // What the next read would return, left for it: waits as a read does,
    // and 0 only at the end of the stream.
    pub fn peek(&self, buf: &mut [u8]) -> io::Result<usize> {
        let handle = self.socket.handle()?;
        let nb = self.nonblocking.load(Relaxed);
        let t = if nb { 1 } else { self.read_timeout_ms.load(Relaxed) };
        let cap = buf.len().min(MAX_PAYLOAD);
        let _one = self.reading.lock().unwrap_or_else(|e| e.into_inner());
        let seq = self.recv_seq.load(Relaxed);
        match peek(handle, &mut buf[..cap], seq, t, true) {
            Err(e) if nb && e.kind() == io::ErrorKind::TimedOut => {
                Err(io::Error::from(io::ErrorKind::WouldBlock))
            }
            r => r,
        }
    }

    // A read waits for bytes, as the std contract asks, and returns 0 only
    // at the end of the stream. net.sockets says which is which: E_RX_EMPTY
    // for nothing queued yet, E_OK with no bytes for the end. It is asked for
    // no more than `buf` holds, since bytes taken from the socket that do
    // not fit would be lost.
    pub fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let handle = self.socket.handle()?;
        let nb = self.nonblocking.load(Relaxed);
        let limit_ms = self.read_timeout_ms.load(Relaxed);
        let began = Instant::now();
        let cap = buf.len().min(MAX_PAYLOAD);
        let _one = self.reading.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            let seq = self.recv_seq.load(Relaxed);
            let mut body = [0u8; 12];
            body[0..4].copy_from_slice(&handle.to_le_bytes());
            body[4..8].copy_from_slice(&seq.to_le_bytes());
            body[8..12].copy_from_slice(&(cap as u32).to_le_bytes());
            let t = if nb { 1 } else { left_ms(limit_ms, began) };
            match sk_answer(OP_RECV, &body, cap, t) {
                Ok((0, rx)) => {
                    self.recv_seq.store(seq.wrapping_add(1), Relaxed);
                    let data = &rx[BODY..];
                    let n = data.len().min(buf.len());
                    buf[..n].copy_from_slice(&data[..n]);
                    return Ok(n);
                }
                Ok((E_RX_EMPTY, _)) => {}
                Ok((status, _)) => return Err(status_error(OP_RECV, status)),
                // The answer may have been lost on its way: the next call
                // keeps this number, so net.sockets sends the same bytes.
                Err(e) if e.kind() == io::ErrorKind::TimedOut => {}
                Err(e) => return Err(e),
            }
            if nb {
                return Err(io::Error::from(io::ErrorKind::WouldBlock));
            }
            if limit_ms != 0 && elapsed_ms(began) >= limit_ms {
                return Err(io::Error::from(io::ErrorKind::TimedOut));
            }
            crate::thread::yield_now();
        }
    }

    pub fn read_buf(&self, mut cursor: BorrowedCursor<'_>) -> io::Result<()> {
        // Never more than the cursor can take: what is read is taken from
        // the socket, so a larger read would lose the rest.
        let mut tmp = [0u8; MAX_PAYLOAD];
        let room = cursor.capacity().min(tmp.len());
        let n = self.read(&mut tmp[..room])?;
        cursor.append(&tmp[..n]);
        Ok(())
    }

    pub fn read_vectored(&self, bufs: &mut [IoSliceMut<'_>]) -> io::Result<usize> {
        for b in bufs {
            if !b.is_empty() {
                return self.read(b);
            }
        }
        Ok(0)
    }

    pub fn is_read_vectored(&self) -> bool {
        false
    }

    pub fn write(&self, buf: &[u8]) -> io::Result<usize> {
        let handle = self.socket.handle()?;
        let nb = self.nonblocking.load(Relaxed);
        let t = if nb { 1 } else { self.write_timeout_ms.load(Relaxed) };
        let n = buf.len().min(MAX_PAYLOAD);
        let mut body = Vec::with_capacity(4 + n);
        body.extend_from_slice(&handle.to_le_bytes());
        body.extend_from_slice(&buf[..n]);
        match sk_timed(OP_SEND, &body, 0, t) {
            Ok(_) => Ok(n),
            Err(e) if nb && e.kind() == io::ErrorKind::TimedOut => {
                Err(io::Error::from(io::ErrorKind::WouldBlock))
            }
            Err(e) => Err(e),
        }
    }

    pub fn write_vectored(&self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
        for b in bufs {
            if !b.is_empty() {
                return self.write(b);
            }
        }
        Ok(0)
    }

    pub fn is_write_vectored(&self) -> bool {
        false
    }
}

fn elapsed_ms(began: Instant) -> u64 {
    u64::try_from(began.elapsed().as_millis()).unwrap_or(u64::MAX)
}

// The deadline for one call: none when the stream has no read timeout,
// otherwise what is left of it, at least 1 ms.
fn left_ms(limit_ms: u64, began: Instant) -> u64 {
    if limit_ms == 0 { 0 } else { limit_ms.saturating_sub(elapsed_ms(began)).max(1) }
}
