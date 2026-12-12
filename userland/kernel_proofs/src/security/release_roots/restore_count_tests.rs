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

//! Two checks of op 14 (restore_rule.rs, sealed_rule.rs) that a list of
//! good shape alone does not reach: a count past what a release holds over
//! twelve entries that each read, refused without a panic; and the seal
//! compare, which reads all 32 bytes however early they differ. The
//! compare is pinned by behaviour, not by its text: a probe counts every
//! byte the compare takes from the seal it was given.

use core::cell::Cell;

use super::restore_fixture::{empty, printable, sealed, want, CEILING};
use super::restore_rule::{load, seal_matches, BAD_SEAL, SEAL_LEN};
use super::sealed_rule::{decode, BODY_LEN};

#[test]
fn a_count_past_twelve_over_twelve_good_entries_is_refused_without_a_panic() {
    for count in [13u8, 14, 200, 255] {
        let mut list = sealed(12);
        list[16] = count;
        assert!(decode(&list[..BODY_LEN], CEILING, printable).is_none(), "count {count} read");
        // The seal the rule is given vouches for the changed body.
        let mut t = empty();
        let got = load(&mut t, &list, &want(&list), CEILING, printable);
        assert_eq!(got.err(), Some(BAD_SEAL), "count {count} loaded");
        assert_eq!(t.releases(), 0);
    }
}

/// The bytes of `seal`, counting each one taken.
struct Probe<'a> {
    bytes: core::slice::Iter<'a, u8>,
    taken: &'a Cell<usize>,
}

impl<'a> Iterator for Probe<'a> {
    type Item = &'a u8;
    fn next(&mut self) -> Option<&'a u8> {
        let b = self.bytes.next();
        self.taken.set(self.taken.get() + usize::from(b.is_some()));
        b
    }
}

impl ExactSizeIterator for Probe<'_> {
    fn len(&self) -> usize {
        self.bytes.len()
    }
}

#[test]
fn the_seal_compare_reads_every_byte_wherever_the_first_difference_is() {
    let want = [0x5Cu8; SEAL_LEN];
    for at in 0..SEAL_LEN {
        let mut got = want;
        got[at] ^= 0x01;
        let taken = Cell::new(0);
        let probe = Probe { bytes: got.iter(), taken: &taken };
        assert!(!seal_matches(&want, probe));
        assert_eq!(taken.get(), SEAL_LEN, "a difference at byte {at} stopped the compare");
    }
    let taken = Cell::new(0);
    assert!(seal_matches(&want, Probe { bytes: want.iter(), taken: &taken }));
    assert_eq!(taken.get(), SEAL_LEN);
}
