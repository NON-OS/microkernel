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

//! The range of the coordinates, as the pad gives it: the reply to a
//! feature report request.
//!
//! The report: AsahiLinux/linux at 8488d50bbc52,
//! drivers/hid/hid-magicmouse.c, SENSOR_DIMENSIONS_REPORT_ID and its use in
//! magicmouse_open: after the id, a width and a height of 32 bits, then the
//! least x, least y, greatest x and greatest y of 16 bits, signed,
//! little-endian. The ranges written into that file are its fallback for
//! another machine, so none is used here: a pad that does not say has no
//! range. The width and height are not kept, nothing here uses them.

use super::finger::Finger;

pub const SURFACE_REPORT_ID: u8 = 0xd9;
const REPLY_LEN: usize = 17;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Surface {
    min: (i16, i16),
    max: (i16, i16),
}

impl Surface {
    /// The range a reply holds, its id first; bytes after it are not read.
    /// `None` for another id, a short reply, or a range that is empty or
    /// runs backwards.
    pub fn parse(reply: &[u8]) -> Option<Self> {
        let b = reply.first_chunk::<REPLY_LEN>()?;
        let at = |low: u8, high: u8| i16::from_le_bytes([low, high]);
        let min = (at(b[9], b[10]), at(b[11], b[12]));
        let max = (at(b[13], b[14]), at(b[15], b[16]));
        let whole = b[0] == SURFACE_REPORT_ID && min.0 < max.0 && min.1 < max.1;
        whole.then_some(Self { min, max })
    }

    /// The greatest x and y `place` gives.
    pub fn span(&self) -> (u32, u32) {
        (above(self.max.0, self.min.0), above(self.max.1, self.min.1))
    }

    /// Where the finger is, from 0 at the far left corner, y growing toward
    /// the user as a HID touchpad has it. A finger past the range is at its
    /// edge.
    pub fn place(&self, f: &Finger) -> (u32, u32) {
        let x = f.x.clamp(self.min.0, self.max.0);
        let y = f.y.clamp(self.min.1, self.max.1);
        (above(x, self.min.0), above(self.max.1, y))
    }
}

/// How far `a` is above `b`, which is never above it.
fn above(a: i16, b: i16) -> u32 {
    u32::from(a.abs_diff(b))
}
