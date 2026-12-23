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

use super::stolen_rule::{candidate, generation, size, window, Bdsm};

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
fn the_listed_generations_say_where_their_bdsm_is() {
    for device in
        [0x1616, 0x1912, 0x5917, 0x5A84, 0x3184, 0x3E92, 0x9BC5, 0x0A84, 0x1A84, 0x87C0, 0x87CA]
    {
        assert_eq!(generation(device), Some(Bdsm::Low), "{device:#x}");
    }
    for device in [0x8A52, 0x4571, 0x4E55, 0x9A49, 0x4C8A, 0x4680, 0xA7A0] {
        assert_eq!(generation(device), Some(Bdsm::Wide), "{device:#x}");
    }
    for device in
        [0x0042, 0x0102, 0x0166, 0x0412, 0x0A16, 0x0D26, 0x0F31, 0x7D55, 0x56A0, 0x22B0, 0x87C1]
    {
        assert_eq!(generation(device), None, "{device:#x}: older, newer, Cherryview or discrete");
    }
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
fn the_window_drops_the_lock_bit_and_refuses_the_unaligned_and_empty() {
    assert_eq!(window(0x0200, 0x7C80_0001), Some((0x7C80_0000, 64 * MIB)), "locked");
    assert_eq!(window(0x0100, 0x7B00_0000), Some((0x7B00_0000, 32 * MIB)));
    assert_eq!(window(0x0100, 0x7B08_0000), None, "bits below 1 MiB set");
    assert_eq!(window(0x0100, 0x7B00_0002), None, "a reserved low bit set");
    assert_eq!(window(0x0000, 0x7B00_0000), None, "no size");
    assert_eq!(window(0x0100, 0x0000_0001), None, "no base");
    assert_eq!(window(0x0100, u64::MAX & !0xF_FFFF), None, "end does not fit");
}
