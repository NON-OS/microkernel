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

// File reads over the VFS: OP_READ up to 64 KiB a call, plus the BorrowedCursor
// and vectored adapters std Read impl drives through this one primitive.

use super::File;
use crate::io::{self, BorrowedCursor, IoSliceMut};
use crate::sys::fs::nonos::transport::{call, getpid, BODY_OFF, OP_READ};
use crate::vec::Vec;

const MAX_READ: usize = 65_536;

impl File {
    /// Read up to one VFS payload and refuse a reply larger than requested.
    pub fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let want = buf.len().min(MAX_READ);
        let mut body = Vec::with_capacity(12);
        body.extend_from_slice(&getpid().to_le_bytes());
        body.extend_from_slice(&self.fd.to_le_bytes());
        body.extend_from_slice(&(want as u32).to_le_bytes());
        // Leave space to detect an oversized reply before copying any bytes.
        let rx = call(self.port, OP_READ, &body, want + 1)?;
        let data = rx.get(BODY_OFF..).filter(|data| data.len() <= want);
        let Some(data) = data else {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid VFS read reply size"));
        };
        buf[..data.len()].copy_from_slice(data);
        Ok(data.len())
    }

    pub fn read_buf(&self, mut cursor: BorrowedCursor<'_>) -> io::Result<()> {
        // Never more than the cursor can take: the read moves the file
        // offset, so bytes read past its capacity would be skipped.
        let mut tmp = [0u8; 4096];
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
}
