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

//! The splash leaves when setup, the installer or the desktop takes the
//! keyboard from it, not when setup is merely registered. A small router
//! here answers the splash's asks as the input router does: the keyboard
//! is the splash's until a taker asks for it.

use crate::dwell::{over, why};
use crate::hold::{Hold, E_BUSY, REASK_MS};

const E_ACCES: i32 = -13;

// A few asks a second, so setup's keys are not held back long.
const _: () = assert!(REASK_MS <= 500);

/// Who holds the keyboard, as the router would answer the splash.
#[derive(Clone, Copy, PartialEq)]
enum Holder {
    Nobody,
    Splash,
    Setup,
}

fn splash_asks(holder: &mut Holder) -> Result<(), i32> {
    match *holder {
        Holder::Nobody | Holder::Splash => {
            *holder = Holder::Splash;
            Ok(())
        }
        Holder::Setup => Err(E_BUSY),
    }
}

/// Runs the splash's loop from 0 ms to `until` in 10 ms steps; setup takes
/// the keyboard at `setup_asks_at` (negative: never). Returns when the
/// splash stepped aside, if it did, and why.
fn run(until: i64, setup_asks_at: i64, detail: bool) -> Option<(i64, &'static str)> {
    let mut holder = Holder::Nobody;
    let mut hold = Hold::new(splash_asks(&mut holder), 0);
    let mut now = 0;
    while now <= until {
        if setup_asks_at >= 0 && now >= setup_asks_at {
            holder = Holder::Setup;
        }
        if hold.due(now) {
            hold.answer(splash_asks(&mut holder), now);
        }
        if over(now, now, -1, hold.displaced(), detail, 0) {
            return Some((now, why(-1, hold.displaced())));
        }
        now += 10;
    }
    None
}

#[test]
fn a_later_boot_with_setup_waiting_for_the_store_keeps_the_splash_up() {
    // Setup is registered and waits for the store; it asks for nothing.
    assert_eq!(run(10_000, -1, false), None);
}

#[test]
fn a_first_boot_hands_over_on_setups_first_ask() {
    let (at, reason) = run(10_000, 3_000, false).expect("the splash stepped aside");
    assert!((3_000..=3_000 + REASK_MS).contains(&at), "stepped aside at {at}");
    assert_eq!(reason, "the keyboard was handed on");
}

#[test]
fn the_detail_view_does_not_hold_a_taken_screen() {
    let (at, _) = run(10_000, 3_000, true).expect("the splash stepped aside");
    assert!(at <= 3_000 + REASK_MS);
    // Without a taker, the detail view still stays until dismissed.
    assert_eq!(run(40_000, -1, true), None);
    assert!(!over(40_000, 40_000, 1_000, false, true, 0));
}

#[test]
fn a_grab_never_held_is_not_read_as_handed_on() {
    let mut h = Hold::new(Err(E_BUSY), 0);
    h.answer(Err(E_BUSY), REASK_MS);
    assert!(!h.displaced());
    let mut h = Hold::new(Err(-19), 0);
    h.answer(Err(E_BUSY), REASK_MS);
    assert!(!h.displaced());
    // Held later, then refused: handed on.
    h.answer(Ok(()), 2 * REASK_MS);
    h.answer(Err(E_BUSY), 3 * REASK_MS);
    assert!(h.displaced());
}

#[test]
fn only_a_busy_answer_after_holding_reads_as_handed_on() {
    let mut h = Hold::new(Ok(()), 0);
    h.answer(Err(E_ACCES), REASK_MS);
    h.answer(Err(-11), 2 * REASK_MS);
    assert!(!h.displaced());
    h.answer(Err(E_BUSY), 3 * REASK_MS);
    assert!(h.displaced());
}

#[test]
fn the_grab_is_asked_again_a_few_times_a_second_until_handed_on() {
    let mut h = Hold::new(Ok(()), 1_000);
    assert!(!h.due(1_000 + REASK_MS - 1));
    assert!(h.due(1_000 + REASK_MS));
    h.answer(Err(E_BUSY), 1_000 + REASK_MS);
    assert!(!h.due(1_000 + 10 * REASK_MS));
}

#[test]
fn the_desktop_and_the_dwell_keep_their_reasons() {
    assert_eq!(why(5_000, false), "the desktop is up");
    assert_eq!(why(-1, false), "the dwell ran out");
    assert!(over(31_000, 31_000, -1, false, false, 0));
    assert!(over(7_000, 7_000, 5_000, false, false, 0));
    assert!(!over(5_500, 5_500, 5_000, false, false, 0));
}
