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

//! The read-back of a bundle: every chunk of the body read from the target
//! and checked against the hashes streamed from the source, then the
//! hashes themselves, byte for byte, as the kernel of the installed disk
//! will read them.

use nonos_toolchain_bundle::{CHUNK, HASH_LEN};

use super::copy::ToolsCopy;
use super::error::ToolsError;
use super::phase::{Phase, STREAM};
use crate::sink::{BlockSink, SECTOR_SIZE};

impl ToolsCopy {
    pub(super) fn check_body(
        &mut self,
        sink: &mut dyn BlockSink,
        b: usize,
        offset: u64,
    ) -> Result<Phase, ToolsError> {
        let bundle = self.bundle(b)?;
        let r = bundle.record;
        let left = r.body_len.checked_sub(offset).ok_or(ToolsError::Overflow)?;
        let n = usize::try_from(left.min(STREAM as u64)).map_err(|_| ToolsError::Overflow)?;
        let whole = n.checked_next_multiple_of(SECTOR_SIZE).ok_or(ToolsError::Overflow)?;
        let lba =
            self.place(bundle.start.checked_add(offset).ok_or(ToolsError::Overflow)?, whole)?;
        let got = self.buf.get_mut(..whole).ok_or(ToolsError::Overflow)?;
        sink.read_at(lba, got)?;
        /* Only the hashes the record has: the tail past them is sector padding. */
        let count = usize::try_from(r.chunk_count()).map_err(|_| ToolsError::Overflow)?;
        let held = count.checked_mul(HASH_LEN).and_then(|n| self.hashes.get(..n));
        let held = held.ok_or(ToolsError::Overflow)?;
        let first = offset / CHUNK;
        let per = CHUNK / SECTOR_SIZE as u64;
        for (k, chunk) in (0u64..).zip(got.get(..n).unwrap_or_default().chunks(CHUNK as usize)) {
            let i = first.checked_add(k).ok_or(ToolsError::Overflow)?;
            if r.check_chunk(held, i, chunk).is_err() {
                let at = k.checked_mul(per).and_then(|s| lba.checked_add(s));
                return Err(ToolsError::Mismatch { lba: at.ok_or(ToolsError::Overflow)? });
            }
        }
        self.done = self.done.saturating_add(n as u64);
        let end = offset.checked_add(n as u64).ok_or(ToolsError::Overflow)?;
        Ok(if end < r.body_len {
            Phase::CheckBody { b, offset: end }
        } else {
            Phase::CheckHashes { b }
        })
    }

    pub(super) fn check_hashes(
        &mut self,
        sink: &mut dyn BlockSink,
        b: usize,
    ) -> Result<Phase, ToolsError> {
        let bundle = self.bundle(b)?;
        let at = bundle.record.hashes_at().map_err(|e| ToolsError::Bundle(bundle.index, e))?;
        let whole = self.hashes.len();
        let lba = self.place(bundle.start.checked_add(at).ok_or(ToolsError::Overflow)?, whole)?;
        let mut got = alloc::vec![0u8; whole];
        sink.read_at(lba, &mut got)?;
        if let Some(bad) = got.iter().zip(&self.hashes).position(|(a, w)| a != w) {
            let sector = u64::try_from(bad / SECTOR_SIZE).map_err(|_| ToolsError::Overflow)?;
            return Err(ToolsError::Mismatch { lba: lba.saturating_add(sector) });
        }
        Ok(self.after(b))
    }
}
