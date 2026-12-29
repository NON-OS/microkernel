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

//! The shell's save now (save.rs): only the shell's frame saves, it reads
//! only as written, and the shell's wait has an end.

use crate::save::*;

#[test]
fn a_save_reads_back_as_asked_and_answered() {
    for why in [WHY_LOCK, WHY_POWER_OFF] {
        assert_eq!(why_of(&save_request(why)), Some(why));
    }
    for saved in [SAVED, NOTHING_KEPT, NOT_SAVED, NOT_ASKED] {
        let reply = answer(&save_request(WHY_LOCK), true, |_| saved);
        assert_eq!(saved_of(&reply), Some(saved));
    }
    assert!(is_save(&save_request(WHY_LOCK)));
    assert!(!is_save(b"NBX1\x05\0\0\0"));
}

#[test]
fn a_frame_that_does_not_read_is_no_save() {
    let ok = save_request(WHY_POWER_OFF);
    assert_eq!(why_of(&ok[..7]), None, "short");
    assert_eq!(why_of(&[&ok[..], &[0]].concat()), None, "long");
    let mut bad = ok;
    bad[7] = 1;
    assert_eq!(why_of(&bad), None, "its tail is zero");
    assert_eq!(why_of(&save_request(0)), None);
    assert_eq!(why_of(&save_request(3)), None);
    let mut other = ok;
    other[0] = b'X';
    assert_eq!(why_of(&other), None);
    assert_eq!(saved_of(&save_request(NOT_ASKED + 1)), None);
}

#[test]
fn only_the_shell_is_saved_for() {
    let mut asked = Vec::new();
    let reply = answer(&save_request(WHY_LOCK), false, |w| {
        asked.push(w);
        SAVED
    });
    assert_eq!(saved_of(&reply), Some(NOT_ASKED));
    assert!(asked.is_empty(), "nothing saved for another sender");
    let reply = answer(b"NSV1\x09\0\0\0", true, |w| {
        asked.push(w);
        SAVED
    });
    assert_eq!(saved_of(&reply), Some(NOT_ASKED));
    let reply = answer(&save_request(WHY_POWER_OFF), true, |w| {
        asked.push(w);
        NOT_SAVED
    });
    assert_eq!(saved_of(&reply), Some(NOT_SAVED));
    assert_eq!(asked, vec![WHY_POWER_OFF]);
}

#[test]
fn the_shell_waits_a_while_and_no_longer() {
    assert_eq!(wait_ms(WHY_LOCK), LOCK_MS);
    assert_eq!(wait_ms(WHY_POWER_OFF), POWER_OFF_MS);
}
