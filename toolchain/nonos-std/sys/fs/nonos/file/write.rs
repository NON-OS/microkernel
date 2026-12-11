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

// File writes over the VFS: OP_WRITE returns the accepted byte count, plus
// the vectored adapter and the flush/sync no-ops (the store commits each
// write, so there is nothing buffered to force out).

use super::File;
use crate::io::{self, IoSlice};
use crate::sys::fs::nonos::transport::{call, getpid, BODY_OFF, OP_WRITE};
use crate::vec::Vec;

// The most one OP_WRITE carries: the store payload ceiling
// (capsule_vfs protocol MAX_PAYLOAD_BYTES, 65536) less the pid and fd ahead
// of the data. A larger buffer went out as one message the store frame
// cannot hold, and the call failed outright; a write takes what fits and
// says how much, as write may, and write_all sends the rest.
const MAX_WRITE: usize = 65536 - 8;
const WRITE_COUNT_BYTES: usize = 4;

impl File {
    /// Write one VFS payload and refuse a reply that cannot describe the write.
    pub fn write(&self, buf: &[u8]) -> io::Result<usize> {
        let buf = &buf[..buf.len().min(MAX_WRITE)];
        let mut body = Vec::with_capacity(8 + buf.len());
        body.extend_from_slice(&getpid().to_le_bytes());
        body.extend_from_slice(&self.fd.to_le_bytes());
        body.extend_from_slice(buf);
        // Leave one byte of space to distinguish an oversized body from a count.
        let rx = call(self.port, OP_WRITE, &body, WRITE_COUNT_BYTES + 1)?;
        let count = rx.get(BODY_OFF..).and_then(|bytes| bytes.try_into().ok());
        let Some(count) = count else {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid VFS write reply size"));
        };
        let written = u32::from_le_bytes(count) as usize;
        if written > buf.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "VFS write count exceeds request",
            ));
        }
        Ok(written)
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

    pub fn flush(&self) -> io::Result<()> {
        Ok(())
    }

    pub fn fsync(&self) -> io::Result<()> {
        Ok(())
    }

    pub fn datasync(&self) -> io::Result<()> {
        Ok(())
    }
}
