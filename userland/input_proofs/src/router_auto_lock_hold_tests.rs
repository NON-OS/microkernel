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

//! A held lock only defers (state/idle/auto_lock.rs): when the person chose
//! that an idle inhibit (a video, a call, anything the focused window
//! asks for) holds back auto-lock, it holds it back at most three auto-lock
//! times, and never more than 30 minutes past the auto-lock time, after the
//! last input. Only input starts a stretch of its own.

use crate::state::idle::AutoLock;

const MIN: i64 = 60_000;

fn held(minutes: u8) -> AutoLock {
    let mut a = AutoLock::new();
    a.set(minutes, true);
    a
}

#[test]
fn a_held_lock_comes_at_three_auto_lock_times() {
    let a = held(5);
    assert_eq!(a.held_until(), 15 * MIN);
    assert!(!a.due(0, 15 * MIN - 1, true, false), "held while the job runs");
    assert!(a.due(0, 15 * MIN, true, false), "a ten-minute build ran, then the lock");
}

#[test]
fn a_held_lock_comes_within_half_an_hour_past_a_long_auto_lock_time() {
    let a = held(60);
    assert_eq!(a.held_until(), 90 * MIN);
    assert!(!a.due(0, 90 * MIN - 1, true, false));
    assert!(a.due(0, 90 * MIN, true, false));
    let longest = held(u8::MAX);
    assert_eq!(longest.held_until(), (255 + 30) * MIN);
}

#[test]
fn an_inhibit_never_holds_the_desktop_unlocked_for_ever() {
    for minutes in [1, 5, 15, 60, u8::MAX] {
        let a = held(minutes);
        let ceiling = a.held_until();
        assert!(a.due(0, ceiling, true, false), "{minutes}");
        assert!(a.due(0, 10_000 * MIN, true, false), "{minutes}");
        assert!(ceiling <= i64::from(minutes) * MIN + 30 * MIN, "{minutes}");
    }
}

#[test]
fn input_alone_starts_a_stretch_while_held() {
    let mut a = held(5);
    assert!(a.due(0, 15 * MIN, true, false));
    a.told(0);
    assert!(!a.due(0, 40 * MIN, true, false), "told once for the stretch");
    // A key at 20 minutes: a new stretch, held again to its own ceiling.
    assert!(!a.due(20 * MIN, 34 * MIN, true, false));
    assert!(a.due(20 * MIN, 35 * MIN, true, false));
}

#[test]
fn not_chosen_an_inhibit_holds_nothing_back() {
    let mut a = AutoLock::new();
    a.set(5, false);
    assert!(a.due(0, 5 * MIN, true, false));
}
