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

//! The bounds of a staged call (`stage_bounds.rs`, ADR 0004, bounds page): the
//! table of RAM, each edge of each `min`, the image bound of each class, the
//! entries, and no overflow and no share past its total for any `usable`.

use super::bounds::{ARGS_MAX, RECORD_MAX, TRAILER_MAX};
use super::stage::books_run::{RECORDS_BYTES_MAX, RECORDS_MAX};
use super::stage_bounds::*;

const MIB: usize = 1024 * 1024;
pub(super) const CLASSES: [Class; 3] = [Class::Broker, Class::Spawn, Class::Open];

fn shares(usable: usize) -> [usize; 3] {
    CLASSES.map(|c| share(c, usable))
}

#[test]
fn the_table_of_ram_of_the_bounds_page() {
    for (ram, total, broker, open, spawn) in [
        (512 * MIB, 16_384, 8_192, 4_096, 4_096),
        (1024 * MIB, 32_768, 16_384, 8_192, 8_192),
        (4096 * MIB, 131_072, 65_536, 8_192, 57_344),
        (65_536 * MIB, 131_072, 65_536, 8_192, 57_344),
    ] {
        let usable = ram / PAGE_BYTES;
        assert_eq!(stage_total(usable), total, "{ram}");
        let [b, s, o] = shares(usable);
        assert_eq!((b, o, s), (broker, open, spawn), "{ram}");
        assert_eq!(stage_group(usable), broker);
        assert_eq!(account_frames(Class::Open, usable), open / 2);
    }
}

#[test]
fn each_min_turns_at_its_edge() {
    assert_eq!((stage_total(1_048_575), stage_total(1_048_576)), (131_071, 131_072));
    assert_eq!(stage_total(1_048_584), 131_072);
    assert_eq!((stage_total(7), stage_total(8)), (0, 1));
    assert_eq!(stage_group(1_048_576), 65_536);
    assert_eq!(stage_group(1_048_568), 65_535);
    assert_eq!(share(Class::Open, 262_144), 8_192);
    assert_eq!(share(Class::Open, 262_136), 8_191);
    assert_eq!(share(Class::Open, 262_152), 8_192);
    assert_eq!(IMAGE_PAGES_MAX, 65_536);
    assert_eq!(share(Class::Broker, usize::MAX), IMAGE_PAGES_MAX);
}

#[test]
fn the_image_bound_of_each_class() {
    let of = |c, len| Pages::of_image(c, len).map(Pages::get);
    for c in CLASSES {
        assert_eq!(
            (of(c, 0), of(c, 1), of(c, 4096), of(c, 4097)),
            (None, Some(1), Some(1), Some(2))
        );
        assert_eq!(of(c, usize::MAX), None);
    }
    assert_eq!(of(Class::Broker, 256 * MIB), Some(IMAGE_PAGES_MAX));
    assert_eq!(of(Class::Broker, 256 * MIB + 1), None);
    for c in [Class::Spawn, Class::Open] {
        assert_eq!(of(c, 16 * MIB), Some(4096));
        assert_eq!(of(c, 16 * MIB + 1), None);
    }
    assert_eq!(Pages::new(0).map(Pages::get), None);
    assert_eq!(Pages::new(IMAGE_PAGES_MAX).map(Pages::get), Some(IMAGE_PAGES_MAX));
    assert_eq!(Pages::new(IMAGE_PAGES_MAX + 1).map(Pages::get), None);
}

#[test]
fn the_entries_rate_gate_and_records() {
    let e = CLASSES.map(Class::entries);
    assert_eq!(e, [(4, 4), (52, 8), (8, 2)]);
    assert_eq!(e.iter().map(|x| x.0).sum::<usize>(), STAGE_ENTRIES);
    assert_eq!((STAGE_RATE, GATE_TRIES, RECORDS_MAX), (8, 8, 4));
    assert_eq!(RECORDS_BYTES_MAX, 2 * RECORD_MAX + TRAILER_MAX + ARGS_MAX);
    assert_eq!(STAGE_ENTRIES * RECORDS_BYTES_MAX, 27_525_120);
    assert_eq!(CLASSES.map(Class::index), [0, 1, 2]);
}

/// Every `usable` of a sweep over the whole range and its edges: the shares
/// are carved out of the total, the spawn share holds a quarter of it, and
/// one account never holds more than its class.
#[test]
fn no_usable_overflows_or_lets_a_share_pass_its_total() {
    let mut usable = 0usize;
    let mut samples: Vec<usize> = (0..4_096).chain([usize::MAX, usize::MAX - 1]).collect();
    while usable < usize::MAX / 3 {
        usable = usable * 3 + 7;
        samples.extend([usable, usable.wrapping_sub(1), usable + 1]);
    }
    for u in samples {
        let total = stage_total(u);
        let [b, s, o] = shares(u);
        assert_eq!(b + s + o, total, "{u}");
        assert!(s >= total / 4, "{u}");
        assert!(stage_group(u) <= total / 2 && total <= u / 8 + 1);
        for c in CLASSES {
            assert!(account_frames(c, u) <= stage_group(u).max(share(c, u)));
        }
        assert!(account_frames(Class::Open, u) <= o);
    }
}
