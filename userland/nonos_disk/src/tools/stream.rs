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

//! A body streamed from the source to the target, a MiB at a time, each
//! chunk hashed on the way; then the hashes, once they make the root the
//! kernel listed, written after the body where the kernel reads them.

use nonos_toolchain_bundle::{chunk_hash, CHUNK, HASH_LEN};

use super::copy::ToolsCopy;
use super::error::ToolsError;
use super::phase::{Phase, STREAM};
use super::source::ToolsSource;
use crate::sink::{BlockSink, SECTOR_SIZE};

/*
 * Each read starts on a whole number of streams, so on a whole number of
 * chunks, and the chunks of a read are the chunks of the body. A stream is
 * also whole sectors, so every write but the last of a body is too.
 */
const _: () = assert!((STREAM as u64).is_multiple_of(CHUNK) && STREAM.is_multiple_of(SECTOR_SIZE));

impl ToolsCopy {
    pub(super) fn body(
        &mut self,
        source: &mut dyn ToolsSource,
        sink: &mut dyn BlockSink,
        b: usize,
        offset: u64,
    ) -> Result<Phase, ToolsError> {
        let bundle = self.bundle(b)?;
        let r = bundle.record;
        if offset == 0 {
            let count = r.chunk_count().checked_mul(HASH_LEN as u64);
            let count = count.and_then(|c| usize::try_from(c).ok()).ok_or(ToolsError::Overflow)?;
            self.hashes.clear();
            self.hashes.reserve_exact(count);
        }
        let left = r.body_len.checked_sub(offset).ok_or(ToolsError::Overflow)?;
        let n = usize::try_from(left.min(STREAM as u64)).map_err(|_| ToolsError::Overflow)?;
        let piece = self.buf.get_mut(..n).ok_or(ToolsError::Overflow)?;
        source.read(bundle.index, offset, piece).map_err(|e| ToolsError::Read(bundle.index, e))?;
        for chunk in piece.chunks(CHUNK as usize) {
            self.hashes.extend_from_slice(&chunk_hash(chunk));
        }
        let end = offset.checked_add(n as u64).ok_or(ToolsError::Overflow)?;
        /*
         * The last piece is padded with zeros to where the hashes start,
         * the next boundary, which a stream always reaches.
         */
        let sent = if end == r.body_len {
            let at = r.hashes_at().map_err(|e| ToolsError::Bundle(bundle.index, e))?;
            let padded = at.checked_sub(offset).and_then(|p| usize::try_from(p).ok());
            let padded = padded.filter(|&p| p <= STREAM).ok_or(ToolsError::Overflow)?;
            self.buf.get_mut(n..padded).ok_or(ToolsError::Overflow)?.fill(0);
            padded
        } else {
            n
        };
        let at = self.place(bundle.start.checked_add(offset).ok_or(ToolsError::Overflow)?, sent)?;
        let bytes = self.buf.get(..sent).ok_or(ToolsError::Overflow)?;
        sink.write_at(at, bytes)?;
        self.done = self.done.saturating_add(n as u64);
        if end < r.body_len {
            return Ok(Phase::Body { b, offset: end });
        }
        r.check_hashes(&self.hashes).map_err(|_| ToolsError::Root(bundle.index))?;
        Ok(Phase::Hashes { b })
    }

    /// The hashes after the body, padded to a sector; flushed with the
    /// body before either is read back.
    pub(super) fn write_hashes(
        &mut self,
        sink: &mut dyn BlockSink,
        b: usize,
    ) -> Result<Phase, ToolsError> {
        let bundle = self.bundle(b)?;
        let at = bundle.record.hashes_at().map_err(|e| ToolsError::Bundle(bundle.index, e))?;
        let padded =
            self.hashes.len().checked_next_multiple_of(SECTOR_SIZE).ok_or(ToolsError::Overflow)?;
        let lba = self.place(bundle.start.checked_add(at).ok_or(ToolsError::Overflow)?, padded)?;
        /* The padding is zero; the root was taken over the hashes alone. */
        self.hashes.resize(padded, 0);
        sink.write_at(lba, &self.hashes)?;
        sink.flush()?;
        Ok(Phase::CheckBody { b, offset: 0 })
    }
}
