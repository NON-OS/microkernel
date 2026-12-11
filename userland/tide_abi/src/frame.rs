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
//! The 16-byte frame every request and reply starts with.

use crate::{Op, Reader, WireError, Writer};

/// "TIDE", read little-endian.
pub const MAGIC: u32 = 0x4544_4954;
pub const VERSION: u16 = 1;
/// One IPC message, the largest frame the engine reads or writes.
pub const MAX_FRAME_BYTES: usize = 1 << 20;

const FLAG_REPLY: u16 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    pub op: Op,
    pub reply: bool,
    /// 0, or a negative errno; only a reply carries one.
    pub status: i32,
}

impl Frame {
    pub const SIZE: usize = 16;

    pub fn request(op: Op) -> Frame {
        Frame { op, reply: false, status: 0 }
    }

    pub fn reply(op: Op, status: i32) -> Frame {
        Frame { op, reply: true, status }
    }

    pub fn put(&self, w: &mut Writer) -> Result<(), WireError> {
        w.u32(MAGIC)?;
        w.u16(VERSION)?;
        w.u16(self.op as u16)?;
        w.u16(if self.reply { FLAG_REPLY } else { 0 })?;
        w.u16(0)?;
        w.i32(self.status)
    }

    /// Reads a frame. A request carries no status, and no flag but reply is
    /// defined, so either set is refused rather than ignored.
    pub fn get(r: &mut Reader) -> Result<Frame, WireError> {
        if r.u32()? != MAGIC {
            return Err(WireError::BadMagic);
        }
        if r.u16()? != VERSION {
            return Err(WireError::BadVersion);
        }
        let op = r.u16()?;
        let flags = r.u16()?;
        let reserved = r.u16()?;
        let status = r.i32()?;
        if flags & !FLAG_REPLY != 0 || reserved != 0 || status > 0 {
            return Err(WireError::BadValue);
        }
        let reply = flags & FLAG_REPLY != 0;
        if !reply && status != 0 {
            return Err(WireError::BadValue);
        }
        let op = Op::from_u16(op).ok_or(WireError::UnknownOp)?;
        Ok(Frame { op, reply, status })
    }
}
