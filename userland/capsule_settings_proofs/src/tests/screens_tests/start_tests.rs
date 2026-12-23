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

//! How long the first frame waits for the store: until it has what was kept,
//! and never past the bound.

use super::shell_keep::display_start::{step, Step, WAIT_MS};

#[test]
fn a_store_that_is_ready_is_read_before_the_first_frame() {
    for waited in [0, 400, WAIT_MS, WAIT_MS * 9] {
        assert_eq!(step(Some(true), waited), Step::Replay, "after {waited} ms");
    }
}

#[test]
fn a_store_that_is_not_ready_holds_the_lock_screen_no_longer_than_the_bound() {
    let (mut waited, mut asks) = (0, 0);
    while let Step::Wait(ms) = step(Some(false), waited) {
        assert!(ms > 0, "a wait of nothing spins");
        (waited, asks) = (waited + ms as i64, asks + 1);
    }
    assert!((WAIT_MS..WAIT_MS + 100).contains(&waited) && asks > 10, "{waited} ms, {asks} asks");
    assert_eq!(step(Some(false), -1), Step::GoOn, "a clock that stepped back");
    assert_eq!(step(None, 0), Step::GoOn, "an image with no store");
}
