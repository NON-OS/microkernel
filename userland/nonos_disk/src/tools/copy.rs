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

//! The copy of the tools partition, in steps (adr/0024, region, "On an
//! installed disk"):
//!
//! 1. the first sector of the list zeroed and flushed, so a region of an
//!    earlier install or update, or one cut off later, names no bundle;
//! 2. each bundle: its body streamed from the source a MiB at a time, each
//!    chunk hashed as it passes; the hashes held to the root the kernel
//!    listed, then written after the body; flushed; the body read back and
//!    each chunk checked against those hashes, then the hashes read back;
//! 3. the list, every sector but its first, flushed, then its first, which
//!    holds the magic, flushed and the list read back in the same step.
//!
//! A stop before 3 leaves the first sector zero: the kernel serves
//! nothing. Bytes outside the records, the padding and the gaps, are not
//! read back: the kernel reads none of them.

use alloc::vec::Vec;

use super::error::ToolsError;
use super::phase::{Phase, ToolsProgress, STREAM};
use super::plan::ToolsPlan;
use super::source::ToolsSource;
use crate::sink::{BlockSink, SECTOR_SIZE};

pub struct ToolsCopy {
    pub(super) plan: ToolsPlan,
    /// The first sector of the partition on the target.
    pub(super) first: u64,
    /// Its length in bytes: no transfer of the copy reaches past it.
    pub(super) partition: u64,
    pub(super) phase: Phase,
    /// The chunk hashes of the bundle being copied.
    pub(super) hashes: Vec<u8>,
    pub(super) buf: Vec<u8>,
    pub(super) done: u64,
    pub(super) total: u64,
}

impl ToolsCopy {
    /// The copy of `plan` into the partition of `sectors` that starts at
    /// sector `first`, refused before any write when the region the plan
    /// lays out does not fit it.
    pub fn new(plan: ToolsPlan, first: u64, sectors: u64) -> Result<ToolsCopy, ToolsError> {
        let partition = sectors.checked_mul(SECTOR_SIZE as u64).ok_or(ToolsError::Overflow)?;
        if plan.len > partition {
            return Err(ToolsError::TooLarge { needed: plan.len, have: partition });
        }
        let body = plan.bundles.iter().try_fold(0u64, |s, b| s.checked_add(b.record.body_len));
        let total = body.and_then(|s| s.checked_mul(2)).ok_or(ToolsError::Overflow)?;
        let (buf, hashes) = (alloc::vec![0u8; STREAM], Vec::new());
        let phase = Phase::Clear;
        Ok(ToolsCopy { plan, first, partition, phase, hashes, buf, done: 0, total })
    }

    /// One step: a MiB of a body written or read back, or one write of the
    /// list. Call until `Done`. The first error ends the copy: every later
    /// step answers it again and touches nothing, so a caller that steps on
    /// can never reach the list. An error where the first sector of the
    /// list may hold a list, its clear or its own write, zeroes it again
    /// (place.rs).
    pub fn step(
        &mut self,
        source: &mut dyn ToolsSource,
        sink: &mut dyn BlockSink,
    ) -> Result<ToolsProgress, ToolsError> {
        let next = match self.phase {
            Phase::Done => return Ok(ToolsProgress::Done),
            Phase::Failed(e) => return Err(e),
            phase => self.advance(phase, source, sink),
        };
        if next.is_err() && matches!(self.phase, Phase::Clear | Phase::ListHead) {
            self.unlist(sink);
        }
        self.phase = next.unwrap_or_else(Phase::Failed);
        match self.phase {
            Phase::Done => Ok(ToolsProgress::Done),
            Phase::Failed(e) => Err(e),
            _ => Ok(ToolsProgress::Copying { done: self.done, total: self.total }),
        }
    }

    fn advance(
        &mut self,
        phase: Phase,
        source: &mut dyn ToolsSource,
        sink: &mut dyn BlockSink,
    ) -> Result<Phase, ToolsError> {
        match phase {
            Phase::Clear => self.clear(sink),
            Phase::Body { b, offset } => self.body(source, sink, b, offset),
            Phase::Hashes { b } => self.write_hashes(sink, b),
            Phase::CheckBody { b, offset } => self.check_body(sink, b, offset),
            Phase::CheckHashes { b } => self.check_hashes(sink, b),
            Phase::ListTail => self.list_tail(sink),
            Phase::ListHead => self.list_head(sink),
            Phase::Done | Phase::Failed(_) => Ok(phase),
        }
    }
}
