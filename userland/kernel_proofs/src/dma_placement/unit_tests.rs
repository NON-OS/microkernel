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

//! Grants on a 16 KiB unit (dma/unit_rule.rs) against a model of the frame
//! allocator: every grant starts on a unit boundary and holds whole units,
//! the frames trimmed off either side go back, and no unit ever holds frames
//! of two grants. A 4 KiB unit places as before. Fuzzed over random lengths
//! and allocator positions.

use super::unit_rule::{asked, grant_unit, rounded, trim, FRAME};

const DART: u64 = 1 << 14;

#[test]
fn the_unit_is_the_smallest_leaf_and_never_below_a_frame() {
    assert_eq!(grant_unit(DART), DART);
    assert_eq!(grant_unit(1 << 12), FRAME);
    assert_eq!(grant_unit((1 << 12) | (1 << 21) | (1 << 30)), FRAME);
    assert_eq!(grant_unit((1 << 14) | (1 << 25)), DART);
    assert_eq!(grant_unit(0), FRAME, "no unit in force");
    assert_eq!(grant_unit(1 << 9), FRAME, "a leaf below a frame");
}

#[test]
fn lengths_round_up_to_whole_units() {
    assert_eq!(rounded(4096, DART), Some(DART));
    assert_eq!(rounded(DART, DART), Some(DART));
    assert_eq!(rounded(DART + 4096, DART), Some(2 * DART));
    assert_eq!(rounded(8192, FRAME), Some(8192), "a frame unit changes nothing");
    assert_eq!(rounded(u64::MAX - 100, DART), None);
}

/// A bump allocator of frames at an arbitrary frame offset, recording who
/// holds each frame: the view of the general allocator.
struct Frames {
    next: u64,
    owner: std::collections::BTreeMap<u64, u32>,
}

impl Frames {
    fn take(&mut self, n: u64) -> u64 {
        let at = self.next;
        self.next += n * FRAME;
        at
    }
    /// The alloc_and_zero of the kernel for grant `id`: take `asked`, trim, give
    /// the head and tail back (to `other`, who may take them next).
    fn grant(&mut self, id: u32, length: u64, unit: u64, other: u32) -> (u64, u64) {
        let length = rounded(length, unit).unwrap();
        let pages = length / FRAME;
        let raw = self.take(asked(pages, unit).unwrap());
        let (start, head) = trim(raw, unit).unwrap();
        let want = asked(pages, unit).unwrap();
        for f in 0..head {
            self.owner.insert(raw + f * FRAME, other);
        }
        for f in 0..pages {
            assert!(self.owner.insert(start + f * FRAME, id).is_none(), "a frame given twice");
        }
        for f in 0..(want - head - pages) {
            self.owner.insert(start + (pages + f) * FRAME, other);
        }
        (start, length)
    }
}

fn units_are_unshared(f: &Frames, unit: u64, grants: &[(u32, u64, u64)]) {
    for &(id, start, length) in grants {
        assert_eq!(start % unit, 0, "grant {id} starts off a unit boundary");
        assert_eq!(length % unit, 0, "grant {id} holds part of a unit");
        let mut at = start;
        while at < start + length {
            assert_eq!(f.owner.get(&at), Some(&id), "unit at {at:#x} shared");
            at += FRAME;
        }
    }
}

#[test]
fn a_16k_unit_gives_each_grant_whole_units_of_its_own() {
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut rnd = |m: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % m
    };
    for round in 0..200 {
        let mut f = Frames { next: 0x8000_0000 + rnd(64) * FRAME, owner: Default::default() };
        let mut grants = Vec::new();
        for id in 1..=20u32 {
            if rnd(3) == 0 {
                f.take(1 + rnd(5)); // something else takes frames between grants
            }
            let length = (1 + rnd(40)) * FRAME;
            let (start, len) = f.grant(id, length, DART, 1000 + round);
            assert!(len >= length && len - length < DART);
            grants.push((id, start, len));
        }
        units_are_unshared(&f, DART, &grants);
    }
}

#[test]
fn a_4k_unit_takes_exactly_what_was_asked() {
    assert_eq!(asked(7, FRAME), Some(7));
    assert_eq!(trim(0x1234_5000, FRAME), Some((0x1234_5000, 0)));
    assert_eq!(asked(4, DART), Some(7));
    assert_eq!(trim(0x1234_5000, DART), Some((0x1234_8000, 3)));
}
