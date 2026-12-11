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
//! Records after a place already read: for the reader of a writer, which
//! checked everything before `from` when it read it (or wrote it) and needs
//! only what was appended since. The chain is not walked again; each
//! record head and body are still read whole.

use crate::error::LogError;
use crate::reader::Record;
use crate::record::{RecordHead, RECORD_HEAD_LEN};

pub struct After<'a> {
    rest: &'a [u8],
    at: usize,
}

/// The records in `bytes` from byte `from`, which must be where a record
/// starts.
pub fn records_after(bytes: &[u8], from: usize) -> After<'_> {
    After { rest: bytes.get(from..).unwrap_or(&[]), at: from }
}

impl<'a> After<'a> {
    /// The byte offset of the next record, to start from next time.
    pub fn offset(&self) -> usize {
        self.at
    }
}

impl<'a> Iterator for After<'a> {
    type Item = Result<Record<'a>, LogError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.rest.is_empty() {
            return None;
        }
        let read = || -> Result<(Record<'a>, usize), LogError> {
            let head =
                RecordHead::decode(self.rest.get(..RECORD_HEAD_LEN).ok_or(LogError::Truncated)?)?;
            let end = RECORD_HEAD_LEN + head.len as usize;
            let body = self.rest.get(RECORD_HEAD_LEN..end).ok_or(LogError::Truncated)?;
            Ok((Record { head, body }, end))
        };
        match read() {
            Ok((record, len)) => {
                self.rest = &self.rest[len..];
                self.at += len;
                Some(Ok(record))
            }
            Err(e) => {
                self.rest = &[];
                Some(Err(e))
            }
        }
    }
}
