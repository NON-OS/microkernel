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
//! When net.core says no network card started: once, a minute after
//! it first looked and found no NIC driver running, and never while one runs.

use crate::card_wait::{CardWait, NO_CARD_SAY_MS};

#[test]
fn no_driver_is_said_once_after_the_wait() {
    let mut w = CardWait::new();
    assert!(!w.observe(500, false));
    assert!(!w.observe(500 + NO_CARD_SAY_MS - 1, false));
    assert!(w.observe(500 + NO_CARD_SAY_MS, false));
    assert!(!w.observe(500 + 10 * NO_CARD_SAY_MS, false), "once");
}

#[test]
fn a_running_driver_is_never_said() {
    let mut w = CardWait::new();
    for t in 0..100 {
        assert!(!w.observe(t * 1_000, true));
    }
}

#[test]
fn a_driver_that_came_up_then_went_starts_the_wait_again() {
    let mut w = CardWait::new();
    assert!(!w.observe(0, false));
    assert!(!w.observe(5_000, true));
    assert!(!w.observe(6_000, false));
    assert!(!w.observe(6_000 + NO_CARD_SAY_MS - 1, false));
    assert!(w.observe(6_000 + NO_CARD_SAY_MS, false));
}
