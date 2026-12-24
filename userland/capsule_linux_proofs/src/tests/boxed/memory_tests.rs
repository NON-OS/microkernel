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

//! A boxed run's memory ceiling (boxed/memory.rs) and what a guest holds
//! (guest/held.rs): a page two regions lay down is counted once, and a take
//! past the line is refused.

use crate::boxed::memory::{ceiling, Ledger, STRICT};
use crate::boxed::preset::Preset;
use crate::linux::guest::held::{backed_in, to_back};
use crate::linux::guest::Region;

const MIB: u64 = 1 << 20;

fn backed(at: u64, len: u64) -> Region {
    Region { at, len, backed: true, access: true, ..Region::default() }
}

fn held(regions: &[Region]) -> u64 {
    backed_in(regions, 0, u64::MAX)
}

#[test]
fn a_page_two_regions_lay_down_is_counted_once() {
    // Two ELF segments sharing their middle page.
    let r = [backed(0x1000, 0x2000), backed(0x2000, 0x2000)];
    assert_eq!(held(&r), 0x3000);
    assert_eq!(backed_in(&r, 0x2000, 0x1000), 0x1000);
    assert_eq!(backed_in(&r, 0x0, 0x1800), 0x800, "a window cuts a region");
    assert_eq!(to_back(&r, 0x3000, 0x2000), 0x1000, "only the part not held is added");
    let reserved = Region { backed: false, ..backed(0x8000, 0x1000) };
    assert_eq!(held(&[reserved]), 0, "a reservation holds no page");
}

#[test]
fn a_take_past_the_line_is_refused_and_counted() {
    let mut l = Ledger::new(Some(10 * MIB), 2 * MIB);
    assert_eq!(l.room(), Some(8 * MIB), "the private folders' quota is set aside");
    assert!(l.take(8 * MIB), "up to the line");
    assert!(!l.take(1), "one byte past it");
    assert!(l.take(0), "nothing more is never past it");
    assert_eq!((l.pages, l.peak, l.refused), (8 * MIB, 8 * MIB, 1));
    l.give(3 * MIB);
    assert!(l.take(3 * MIB), "what was given back is room again");
    assert!(!l.take(MIB));
    assert_eq!(l.refused, 2);
}

#[test]
fn only_a_strict_box_has_a_ceiling_by_default() {
    assert_eq!(ceiling(Preset::Strict), Some(STRICT));
    assert_eq!(STRICT, 512 * MIB);
    for p in [Preset::Offline, Preset::Allow, Preset::Learn] {
        assert_eq!(ceiling(p), None);
    }
    let mut free = Ledger::new(None, 0);
    assert!(free.take(u64::MAX), "no ceiling, no line");
}
