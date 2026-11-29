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

//! The exit or the guard a set cannot fill, and the empty set.

use super::{flat, pool};
use crate::path::short_of;

#[test]
fn no_web_exit_is_named_as_the_exit() {
    let mut p = pool();
    p.iter_mut().for_each(|r| r.exits_web = false);
    assert_eq!(short_of(&p, &flat()), Some(&b"no relay may be the exit"[..]));
}

#[test]
fn no_stable_guard_is_named_as_the_guard() {
    let mut p = pool();
    p.iter_mut().for_each(|r| r.flags.stable = false);
    assert_eq!(short_of(&p, &flat()), Some(&b"no relay may be the guard"[..]));
}

#[test]
fn weights_that_zero_a_position_empty_it() {
    let mut w = flat();
    (w.wee, w.wed) = (0, 0);
    assert_eq!(short_of(&pool(), &w), Some(&b"no relay may be the exit"[..]));
}

#[test]
fn an_empty_set_is_short_of_its_first_hop() {
    assert_eq!(short_of(&[], &flat()), Some(&b"no relay may be the exit"[..]));
}
