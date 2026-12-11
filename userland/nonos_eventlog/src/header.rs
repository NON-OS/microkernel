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
//! The 32 bytes a log starts with: what it is, which log, and when it began.

use alloc::vec::Vec;

use crate::bytes::{Cursor, Put};
use crate::error::LogError;

pub const MAGIC: [u8; 4] = *b"NEVL";
pub const VERSION: u16 = 1;
pub const HEADER_LEN: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogHeader {
    /// Sixteen random bytes drawn when the log is created; a fork draws its
    /// own and names its parent in its first record.
    pub log_id: [u8; 16],
    /// Wall-clock milliseconds since the Unix epoch at the start of the log.
    /// Record times count from here.
    pub start_ms: u64,
}

impl LogHeader {
    pub fn encode(&self, out: &mut Vec<u8>) {
        Put::new(out)
            .bytes(&MAGIC)
            .u16(VERSION)
            .u16(HEADER_LEN as u16)
            .bytes(&self.log_id)
            .u64(self.start_ms);
    }

    pub fn decode(input: &[u8]) -> Result<LogHeader, LogError> {
        let Some(head) = input.get(..HEADER_LEN) else { return Err(LogError::Truncated) };
        let mut c = Cursor::new(head);
        if c.array::<4>()? != MAGIC {
            return Err(LogError::BadMagic);
        }
        if c.u16()? != VERSION {
            return Err(LogError::BadVersion);
        }
        if c.u16()? as usize != HEADER_LEN {
            return Err(LogError::BadHeaderLen);
        }
        let log_id = c.array()?;
        let start_ms = c.u64()?;
        c.finish()?;
        Ok(LogHeader { log_id, start_ms })
    }
}
