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
//! Naming the machine's audio when it cannot play.
//! The lids' rule: read every two seconds while there is a lid, open when
//! any lid reads open, and told to the kernel only when the state it reads
//! is one the kernel does not have.

use crate::lid_rule::{
    combined, due, next, say_again, say_unread, tell, AGAIN, LID_POLL_MS, UNREAD,
};

#[test]
fn a_lid_is_read_every_two_seconds_and_no_lid_never() {
    assert_eq!(LID_POLL_MS, 2_000);
    assert_eq!(next(1_000), 3_000);
    assert_eq!(next(u64::MAX), u64::MAX, "the clock at its end");
    assert!(due(true, 3_000, 3_000) && !due(true, 2_999, 3_000));
    assert!(!due(false, 9_000, 0), "a machine without a lid");
}

#[test]
fn any_lid_open_is_open_and_an_unread_lid_counts_for_nothing() {
    assert_eq!(combined([Some(false), Some(true)]), Some(true));
    assert_eq!(combined([Some(true), Some(false)]), Some(true));
    assert_eq!(combined([Some(false), None, Some(false)]), Some(false));
    assert_eq!(combined([None, Some(true)]), Some(true));
    assert_eq!(combined([None, None]), None);
    assert_eq!(combined([]), None);
}

#[test]
fn the_kernel_is_told_only_a_state_it_does_not_have() {
    assert_eq!(tell(None, Some(false)), Some(false), "the first reading");
    assert_eq!(tell(Some(false), Some(true)), Some(true));
    assert_eq!(tell(Some(true), Some(true)), None);
    assert_eq!(tell(Some(true), None), None, "nothing read, nothing told");
}

/// A seeded xorshift, for the sweep below.
fn below(state: &mut u64, n: u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state % n
}

#[test]
fn the_lids_combine_to_open_if_any_is_and_closed_only_if_all_read_are_in_any_order() {
    let mut r = 0x11D_u64.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    for _ in 0..2_000 {
        let n = below(&mut r, 6) as usize;
        let mut lids: Vec<Option<bool>> =
            (0..n).map(|_| [None, Some(false), Some(true)][below(&mut r, 3) as usize]).collect();
        let want = if lids.contains(&Some(true)) {
            Some(true)
        } else if lids.contains(&Some(false)) {
            Some(false)
        } else {
            None
        };
        assert_eq!(combined(lids.clone()), want, "{lids:?}");
        lids.reverse();
        assert_eq!(combined(lids.clone()), want, "order: {lids:?}");
        for told in [None, Some(false), Some(true)] {
            let t = tell(told, want);
            assert!(t.is_none() || t != told, "told again");
            assert_eq!(t.is_some(), want.is_some() && want != told, "{told:?} {want:?}");
        }
    }
}

#[test]
fn an_unread_lid_is_said_once_until_a_lid_is_read_again() {
    assert!(say_unread(true, None, false));
    assert!(!say_unread(true, None, true), "said already");
    assert!(!say_unread(true, Some(false), false), "read");
    assert!(!say_unread(false, None, false), "no lid");
    let w = core::str::from_utf8(UNREAD).unwrap();
    assert!(w.starts_with("Lid: ") && !w.contains('_') && !w.contains('='), "{w}");
}

#[test]
fn a_lid_read_again_after_it_was_unread_is_said_once() {
    assert!(say_again(Some(true), true) && say_again(Some(false), true));
    assert!(!say_again(Some(true), false), "never said unread");
    assert!(!say_again(None, true), "still unread");
    let mut said = false;
    let mut lines = Vec::new();
    for read in [Some(true), None, None, Some(false), Some(true), None, Some(true)] {
        lines.push((say_unread(true, read, said), say_again(read, said)));
        said = read.is_none();
    }
    let want = [(false, false), (true, false), (false, false), (false, true)];
    assert_eq!(lines[..4], want);
    assert_eq!(lines[4..], [(false, false), (true, false), (false, true)]);
    for w in [UNREAD, AGAIN] {
        let w = core::str::from_utf8(w).unwrap();
        assert!(w.starts_with("Lid: ") && !w.contains('_') && w.len() < 256, "{w}");
    }
}
