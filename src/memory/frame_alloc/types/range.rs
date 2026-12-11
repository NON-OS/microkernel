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

use super::super::constants::FRAME_SIZE;
use super::super::error::{FrameAllocError, FrameResult};
use crate::memory::addr::PhysAddr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameRange {
    pub start: PhysAddr,
    pub end: PhysAddr,
}

impl FrameRange {
    pub fn new(start: PhysAddr, end: PhysAddr) -> FrameResult<Self> {
        if start.as_u64() >= end.as_u64() {
            return Err(FrameAllocError::InvalidRegion);
        }
        if !start.is_aligned(FRAME_SIZE) || !end.is_aligned(FRAME_SIZE) {
            return Err(FrameAllocError::RegionNotAligned);
        }
        Ok(Self { start, end })
    }

    /// The whole frames from the start, rounded up to a frame, to the end.
    /// Nothing here can overflow: the padding to the next frame boundary is
    /// compared with the length before it is taken away.
    pub fn frames_remaining(&self) -> usize {
        let (start, end) = (self.start.as_u64(), self.end.as_u64());
        if start >= end {
            return 0;
        }
        let rem = start % FRAME_SIZE;
        let pad = if rem == 0 { 0 } else { FRAME_SIZE - rem };
        if pad >= end - start {
            0
        } else {
            ((end - start - pad) / FRAME_SIZE) as usize
        }
    }

    pub fn is_exhausted(&self) -> bool {
        self.frames_remaining() == 0
    }
}
