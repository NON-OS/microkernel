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

//! The seal and the layout of op 14 (restore_rule.rs): a list loads only
//! when all 32 bytes of its seal match the seal of its body, so one byte
//! changed anywhere in 1021 loads none of it.

use super::restore_fixture::{empty, entries, printable, sealed, snapshot, want, CEILING};
use super::restore_rule::{load, seal_matches, BAD_SEAL, SEAL_LEN};
use super::sealed::SEALED_LEN;
use super::sealed_rule::BODY_LEN;

#[test]
fn a_list_whose_seal_checks_loads_every_root_pinned() {
    for n in [0u8, 1, 5, 12] {
        let list = sealed(n);
        let mut t = empty();
        let kept = load(&mut t, &list, &want(&list), CEILING, printable).expect("a good list");
        assert_eq!((kept.n, kept.generation), (n as usize, 7));
        for (root, pin) in entries(n) {
            assert_eq!(t.pinned(&root).map(|(_, p)| p), Some(pin), "a root not restored");
        }
        assert_eq!(t.releases(), n as usize);
    }
}

#[test]
fn every_byte_of_a_sealed_list_flipped_is_refused_and_loads_nothing() {
    let good = sealed(4);
    assert_eq!(good.len(), SEALED_LEN);
    for at in 0..SEALED_LEN {
        for flip in [0x01u8, 0x80] {
            let mut list = good.clone();
            list[at] ^= flip;
            let mut t = empty();
            let before = snapshot(&t);
            let got = load(&mut t, &list, &want(&list), CEILING, printable);
            assert_eq!(got.err(), Some(BAD_SEAL), "byte {at} flipped by {flip:#x} loaded");
            assert_eq!(snapshot(&t), before, "byte {at}: the table changed");
        }
    }
}

#[test]
fn the_seal_is_compared_in_all_of_its_bytes() {
    let want = [0x33u8; SEAL_LEN];
    assert!(seal_matches(&want, want.iter()));
    for at in 0..SEAL_LEN {
        let mut got = want;
        got[at] ^= 0x40;
        assert!(!seal_matches(&want, got.iter()), "byte {at} of the seal not compared");
    }
    assert!(!seal_matches(&want, want[..SEAL_LEN - 1].iter()), "a short seal");
    assert!(!seal_matches(&want, [0x33u8; SEAL_LEN + 1].iter()), "a long seal");
}

#[test]
fn a_seal_that_checks_over_a_list_out_of_shape_still_loads_nothing() {
    // A body the seal vouches for, but its count past what a release holds.
    let mut list = sealed(2);
    list[16] = 13;
    let mut t = empty();
    let got = load(&mut t, &list, &want(&list), CEILING, printable);
    assert_eq!(got.err(), Some(BAD_SEAL));
    assert_eq!(t.releases(), 0);
}

#[test]
fn a_list_of_another_length_is_refused_before_its_seal_is_read() {
    let good = sealed(1);
    let mut t = empty();
    for len in [0, BODY_LEN, SEALED_LEN - 1] {
        let got = load(&mut t, &good[..len], &want(&good), CEILING, printable);
        assert_eq!(got.err(), Some(BAD_SEAL), "length {len}");
    }
    let mut long = good.clone();
    long.push(0);
    assert_eq!(load(&mut t, &long, &want(&good), CEILING, printable).err(), Some(BAD_SEAL));
    assert_eq!(t.releases(), 0);
}
