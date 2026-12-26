// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! How long the full-screen loop waits for a key.

use install_screen_proofs::install::full::wait::{ask_grab, wait_ms, Due, REGRAB_MS};
use nonos_brand::screen::commits::RETRY_MS;

/// With nothing due it waits until the keyboard is asked for again, never
/// without end: a grab the router let go of comes back.
#[test]
fn it_waits_no_longer_than_the_keyboard_is_asked_for_again() {
    assert_eq!(wait_ms(Due::default()), REGRAB_MS);
    let due = |busy, keyboard, commit, watch| wait_ms(Due { busy, keyboard, commit, watch });
    for n in 1..16u8 {
        let on = |bit: u8| n & bit != 0;
        assert!(due(on(1), on(2), on(4), on(8)) > 0, "{n}");
    }
    assert_eq!(due(false, false, true, true), RETRY_MS, "a commit owed is not left to the disks");
    assert_eq!(due(true, true, true, true), 1, "a write is never held up");
}

/// Asked for on every pass until held, then again once a second.
#[test]
fn the_keyboard_is_asked_for_again_while_held() {
    assert!(ask_grab(false, 7, 7));
    assert!(!ask_grab(true, 7 + REGRAB_MS as i64 - 1, 7));
    assert!(ask_grab(true, 7 + REGRAB_MS as i64, 7));
}
