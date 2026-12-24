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

//! Which reads of the SSD go out: those wholly inside namespace 1. The ring
//! asks `admits` once more as it sends, so a read made for a larger
//! namespace, before a new start, is held to the one there is.

use super::ans_command::{Buffer, Read};
use super::ans_namespace::Namespace;

/// The read has a block past the end of the namespace.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Beyond;

impl Namespace {
    /// Read the blocks from `lba` on into `buffer`, as many as it holds; or
    /// the buffer back.
    pub fn read(&self, lba: u64, buffer: Buffer) -> Result<Read, (Beyond, Buffer)> {
        let r = Read { lba, buffer };
        match self.admits(&r) {
            Ok(()) => Ok(r),
            Err(why) => Err((why, r.buffer)),
        }
    }

    pub fn admits(&self, r: &Read) -> Result<(), Beyond> {
        let past = r.lba.checked_add(u64::from(r.buffer.blocks()));
        past.filter(|&p| p <= self.blocks()).map(|_| ()).ok_or(Beyond)
    }
}
