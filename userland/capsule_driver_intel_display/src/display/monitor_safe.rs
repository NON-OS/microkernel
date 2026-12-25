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

//! The monitor a replugged port is lit for when its own EDID will not read
//! (`plug_edge`): an EDID written here, E-EDID 1.4 section 3, that lists
//! only the two modes every monitor takes, 1024x768 at 60 Hz (VESA DMT,
//! 65 MHz) preferred and 640x480 at 60 Hz. Everything a mode set reads from
//! a monitor reads it as from any other; STATE says SAFE_MODE while it is
//! the one in the port.

use super::monitor::Monitor;
use super::monitor_read::EDID_MAX;
use crate::engine::gmbus::BLOCK;

/// The size the safe monitor is lit at.
pub const SAFE_SIZE: (u32, u32) = (1024, 768);

/// Polls a port's line is high under a dark output with no EDID before it
/// is lit for the safe monitor: a second, for a monitor still waking.
pub const UNREAD_POLLS: u8 = 10;

const fn safe_edid() -> [u8; BLOCK] {
    let mut b = [0u8; BLOCK];
    let head = [0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0];
    let mut i = 0;
    while i < 8 {
        b[i] = head[i];
        i += 1;
    }
    // Version 1.4, a digital input, no size known.
    (b[18], b[19], b[20]) = (1, 4, 0x80);
    // Established timings: 640x480 at 60 Hz (I, bit 5), 1024x768 at 60 Hz
    // (II, bit 3); no standard timings.
    (b[0x23], b[0x24]) = (1 << 5, 1 << 3);
    let mut s = 38;
    while s < 54 {
        b[s] = 0x01;
        s += 1;
    }
    // 1024x768 at 65 MHz: 320 blank (24, 136 wide), 38 blank (3, 6 high),
    // both syncs negative.
    (b[54], b[55]) = (0x64, 0x19);
    (b[56], b[57], b[58]) = (0x00, 0x40, 0x41);
    (b[59], b[60], b[61]) = (0x00, 0x26, 0x30);
    (b[62], b[63], b[64], b[65]) = (24, 136, 0x36, 0x00);
    b[71] = 0x18;
    let mut d = 1;
    while d < 4 {
        b[54 + d * 18 + 3] = 0x10;
        d += 1;
    }
    let mut sum = 0u8;
    let mut k = 0;
    while k < BLOCK - 1 {
        sum = sum.wrapping_add(b[k]);
        k += 1;
    }
    b[BLOCK - 1] = sum.wrapping_neg();
    b
}

pub const SAFE_EDID: [u8; BLOCK] = safe_edid();

impl Monitor {
    pub fn safe() -> Monitor {
        let mut blob = [0u8; EDID_MAX];
        blob[..BLOCK].copy_from_slice(&SAFE_EDID);
        Monitor { blob, len: BLOCK }
    }

    pub fn is_safe(&self) -> bool {
        self.blob[..self.len] == SAFE_EDID
    }
}
