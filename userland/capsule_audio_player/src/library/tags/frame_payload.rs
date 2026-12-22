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
//! Where a frame's data starts once its format flags are read: a grouping
//! byte or a 4-byte length stepped over, a 2.4 frame unsynchronised on its
//! own read from a copy, and a compressed or encrypted frame left unread.

extern crate alloc;
use alloc::borrow::Cow;

use super::super::sizes::resync;
use super::Frame;

impl Frame<'_> {
    /// The frame's data with any grouping byte or length stepped over, and
    /// where it sits in the caller's buffer when it was not copied. `None`
    /// for compressed or encrypted frames, or flags that outrun the data.
    pub(super) fn payload(&self) -> Option<(Cow<'_, [u8]>, Option<usize>)> {
        let f = self.flags;
        let (skip, unsync) = match self.ver {
            3 => {
                if f & 0xC0 != 0 {
                    return None;
                }
                (usize::from(f & 0x20 != 0), false)
            }
            4 => {
                if f & 0x0C != 0 {
                    return None;
                }
                let skip = usize::from(f & 0x40 != 0) + 4 * usize::from(f & 0x01 != 0);
                (skip, self.unsync || f & 0x02 != 0)
            }
            _ => (0, false),
        };
        let data = self.data.get(skip..)?;
        if unsync {
            Some((Cow::Owned(resync(data)), None))
        } else {
            Some((Cow::Borrowed(data), self.place.map(|p| p + skip)))
        }
    }
}
