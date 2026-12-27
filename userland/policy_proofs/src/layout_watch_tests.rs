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

//! A keyboard driver's layout watch, the shipping `Watch`, mounted beside a
//! stand-in store: it asks at every key while the store answers, so a
//! layout set in setup applies to the very next key; each ask waits a short
//! while at most; and a store that does not answer is left alone for an
//! interval before it is asked again.

use nonos_policy_proto::Field;

use crate::watch_store::watch::{Watch, ASK_TIMEOUT_MS};
use crate::watch_store::{asks, hold};

// An ask holds a key back this long at most.
const _: () = assert!(ASK_TIMEOUT_MS <= 20);

#[test]
fn a_layout_set_right_after_a_key_applies_to_the_very_next_key() {
    let w = Watch::new(Field::KeyboardLayout, 1000);
    hold(Some(0));
    assert_eq!(w.changed(5_000), Some(0), "the first key reads the layout");
    hold(Some(3));
    assert_eq!(w.changed(5_001), Some(3), "a millisecond later, the new layout");
    assert_eq!(w.changed(5_002), None, "unchanged: nothing to apply");
    assert_eq!(asks().len(), 3, "asked at every key");
}

#[test]
fn each_ask_waits_a_short_while_at_most() {
    let w = Watch::new(Field::KeyboardLayout, 1000);
    hold(Some(2));
    let _ = w.changed(10);
    assert_eq!(asks(), [ASK_TIMEOUT_MS]);
}

#[test]
fn a_store_that_does_not_answer_is_left_alone_for_an_interval() {
    let w = Watch::new(Field::KeyboardLayout, 1000);
    hold(None);
    assert_eq!(w.changed(1_000), None);
    assert_eq!(asks().len(), 1);
    assert_eq!(w.changed(1_500), None);
    assert!(asks().is_empty(), "asked again inside the interval");
    hold(Some(4));
    assert_eq!(w.changed(2_000), Some(4), "asked again once it passed");
    assert_eq!(w.changed(2_001), None);
    assert_eq!(asks().len(), 2, "answering, it is asked at every key again");
}
