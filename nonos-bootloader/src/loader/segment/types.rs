// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

use crate::loader::types::{ph_flags, LoadedSegment};

#[derive(Debug, Default)]
pub struct SegmentPermissions {
    pub read_only: usize,
    pub read_write: usize,
    pub read_execute: usize,
    pub read_write_execute: usize,
}

impl SegmentPermissions {
    pub fn from_segments(segments: &[Option<LoadedSegment>]) -> Self {
        let mut perms = Self::default();

        for segment in segments.iter().flatten() {
            let r = (segment.flags & ph_flags::PF_R) != 0;
            let w = (segment.flags & ph_flags::PF_W) != 0;
            let x = (segment.flags & ph_flags::PF_X) != 0;

            match (r, w, x) {
                (true, false, false) => perms.read_only += 1,
                (true, true, false) => perms.read_write += 1,
                (true, false, true) => perms.read_execute += 1,
                (true, true, true) => perms.read_write_execute += 1,
                _ => {}
            }
        }

        perms
    }

    pub fn has_wx_violations(&self) -> bool {
        self.read_write_execute > 0
    }
}
