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

//! Which device addresses MTP is given. The tree names the range its DART is
//! meant for, past 40 bits on the M5. It is used only when that DART
//! reaches all of it; an address is never cut to fit. Pure.

/// Past the addresses the firmware of MTP is linked at, 0x1000000 to
/// 0x10C3000 (macOS 26.7.3, 25G342), in whole pages of 16 KiB.
const PAST_FIRMWARE: u64 = 0x10C_4000;
/// Where the firmware of MTP is linked.
pub const FIRMWARE: core::ops::Range<u64> = 0x100_0000..PAST_FIRMWARE;

/// The window of device addresses, start and end, and why it is that one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Window {
    /// The range of the tree.
    Told(u64, u64),
    /// The tree names one its DART does not reach: below the end of that.
    Short(u64, u64),
    /// The tree names none: all its DART reaches.
    Untold(u64),
}

/// `told` is the range of the tree, base and length; `reach` the first
/// address its DART does not take.
pub fn window(told: Option<(u64, u64)>, reach: u64) -> Window {
    let Some((base, len)) = told else { return Window::Untold(reach) };
    match base.checked_add(len) {
        Some(end) if end <= reach => Window::Told(base, end),
        _ => Window::Short(PAST_FIRMWARE, reach),
    }
}

impl Window {
    pub const fn bounds(self) -> (u64, u64) {
        match self {
            Window::Told(start, end) | Window::Short(start, end) => (start, end),
            Window::Untold(end) => (0, end),
        }
    }

    pub const fn words(self) -> &'static str {
        match self {
            Window::Told(..) => "of the tree",
            Window::Short(..) => "below the range of the tree, which its DART does not reach",
            Window::Untold(_) => "all its DART reaches; the tree names none",
        }
    }
}
