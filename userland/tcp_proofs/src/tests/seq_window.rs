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

//! Sequence space and the send window (RFC 9293 3.4, 3.10.7.4): comparisons
//! hold across the wrap, a window holds its low edge and not its high one,
//! a zero window takes only an empty segment at RCV.NXT, the window is
//! updated from a later segment or a later ACK of the same one, and what may
//! be sent is held to the lesser of the two windows.

use crate::tcp::seq::{acceptable, between, lt};
use crate::tcp::window::{should_update, usable};

#[test]
fn comparisons_hold_across_the_wrap_and_a_window_ends_before_its_edge() {
    assert!(lt(0xFFFF_FFF0, 5), "just before the wrap is before just after it");
    assert!(between(10, 10, 20) && !between(20, 10, 20));
}

#[test]
fn a_zero_window_takes_only_an_empty_segment_at_rcv_nxt() {
    assert!(acceptable(100, 0, 100, 0));
    assert!(!acceptable(101, 0, 100, 0), "an empty segment elsewhere");
    assert!(!acceptable(100, 1, 100, 0), "any data at all");
}

#[test]
fn the_window_is_taken_from_a_later_segment_or_a_later_ack_of_the_same() {
    assert!(should_update(10, 5, 11, 0, 0), "a later segment");
    assert!(should_update(10, 5, 10, 0, 6), "the same segment, a later ACK");
    assert!(!should_update(10, 5, 10, 0, 4), "the same segment, an older ACK");
}

#[test]
fn what_may_be_sent_is_held_to_the_lesser_window() {
    assert_eq!(usable(0, 100, 1000, 500), 400);
    assert_eq!(usable(0, 100, 500, 1000), 400);
}
