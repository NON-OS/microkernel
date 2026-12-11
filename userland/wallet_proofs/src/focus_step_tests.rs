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

//! Every wallet screen by keyboard: the focus walks the controls a screen
//! drew in the order it drew them, wraps at both ends, and starts over at
//! the first when what it held is no longer drawn.

use crate::mounts_market::focus_step::{reveal, settle, step};

#[test]
fn forward_visits_every_control_once_then_wraps() {
    let n = 5;
    let mut at = 0;
    let mut seen = vec![at];
    for _ in 1..n {
        at = step(n, at, false);
        seen.push(at);
    }
    assert_eq!(seen, vec![0, 1, 2, 3, 4]);
    assert_eq!(step(n, at, false), 0);
}

#[test]
fn back_walks_the_other_way_and_wraps() {
    assert_eq!(step(5, 0, true), 4);
    assert_eq!(step(5, 4, true), 3);
    assert_eq!(step(1, 0, true), 0);
}

#[test]
fn a_focus_past_the_end_starts_over() {
    assert_eq!(settle(3, 7), 0);
    assert_eq!(settle(3, 2), 2);
    assert_eq!(step(3, 7, false), 1);
    assert_eq!(step(3, 7, true), 2);
}

#[test]
fn a_screen_with_no_control_has_place_zero() {
    assert_eq!(step(0, 4, false), 0);
    assert_eq!(step(0, 0, true), 0);
    assert_eq!(settle(0, 2), 0);
}

#[test]
fn the_next_control_scrolls_only_as_far_as_needed() {
    assert_eq!(reveal(20, 200, 30, 150, 40, 20), 20);
    assert_eq!(reveal(20, 200, 30, 150, 140, 30), 40);
    assert_eq!(reveal(20, 200, 30, 150, 20, 30), 10);
    assert_eq!(reveal(10, 200, 30, 150, 80, 200), 60);
    assert_eq!(reveal(10, 100, 30, 150, u32::MAX, 10), 100);
    assert_eq!(reveal(0, 100, 30, 150, 0, 30), 0);
    assert_eq!(step(usize::MAX, usize::MAX - 1, true), usize::MAX - 2);
}

#[test]
fn every_release_control_is_reachable_by_pointer_and_keyboard() {
    use crate::wallet::screen::hits::{self, Press};
    use nonos_toolkit::widgets::Rect;

    hits::clear();
    for row in 0..48u8 {
        hits::put(Press::Row(row), Rect::new(0, u32::from(row) * 20, 80, 20));
    }
    assert_eq!(hits::count(), 48);
    for row in 0..48u8 {
        let expected = Some(Press::Row(row));
        assert!(hits::nth(usize::from(row)).is_some_and(|(action, _)| Some(action) == expected));
        assert!(hits::at(5, u32::from(row) * 20 + 1) == expected);
    }
    hits::clear();
    assert_eq!(hits::count(), 0);
    assert!(hits::nth(47).is_none());
    assert!(hits::at(5, 941).is_none());
}
