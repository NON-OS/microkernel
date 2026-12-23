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

use super::stolen_rule::{candidate, size, window};

const MIB: u64 = 1 << 20;

#[test]
fn only_the_intel_display_at_its_place_has_stolen_memory() {
    assert!(candidate(0x8086, 0x03, 0, 0, 0x10));
    assert!(!candidate(0x1002, 0x03, 0, 0, 0x10));
    assert!(!candidate(0x8086, 0x02, 0, 0, 0x10));
    assert!(!candidate(0x8086, 0x03, 1, 0, 0x10));
    assert!(!candidate(0x8086, 0x03, 0, 1, 0x10));
    assert!(!candidate(0x8086, 0x03, 0, 0, 0x11));
}

#[test]
fn the_size_follows_ggc_in_both_steps() {
    assert_eq!(size(0x0000), 0);
    assert_eq!(size(0x0100), 32 * MIB);
    assert_eq!(size(0x0200 | 0xFF), 64 * MIB, "low byte ignored");
    assert_eq!(size(0xEF00), 0xEF * 32 * MIB);
    assert_eq!(size(0xF000), 4 * MIB);
    assert_eq!(size(0xFE00), 60 * MIB);
}

#[test]
fn the_window_takes_the_wide_base_first_and_refuses_the_empty() {
    // A Tiger Lake part: the 64-bit register holds the base.
    assert_eq!(window(0x9A49, 0x0200, 0, 0x7C80_0001), Some((0x7C80_0000, 64 * MIB)));
    // A Skylake part: only the 32-bit register does.
    assert_eq!(window(0x1912, 0x0100, 0x7B00_0001, 0), Some((0x7B00_0000, 32 * MIB)));
    assert_eq!(window(0x1912, 0x0000, 0x7B00_0000, 0), None, "no size");
    assert_eq!(window(0x1912, 0x0100, 0x000F_FFFF, 0), None, "no base");
    assert_eq!(window(0x1912, 0x0100, 0, u64::MAX), None, "end does not fit");
}

#[test]
fn parts_before_the_eighth_generation_answer_none() {
    for device in [0x0042, 0x0102, 0x0166, 0x0412, 0x0A16, 0x0D26, 0x0F31] {
        assert_eq!(window(device, 0x0100, 0x7B00_0000, 0), None, "{device:#x}");
    }
    for device in [0x1616, 0x1912, 0x5917, 0x3E92, 0x8A52, 0x9A49, 0x4680] {
        assert!(window(device, 0x0100, 0x7B00_0000, 0).is_some(), "{device:#x}");
    }
}
