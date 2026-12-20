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

//! No key but Enter after the whole word of the chosen disk, with its plan
//! made, starts a write: not a single key, not a wrong, short or long word,
//! not the word of another disk, not before the plan.

use nonos_app_skeleton::{EventOutcome, KEY_BACKSPACE, KEY_DOWN, KEY_UP};

use super::event::confirm::on_confirm_key;
use super::keys::{enter, keys};
use super::state::{Screen, State};

#[test]
fn the_word_then_enter_starts_the_write_in_any_case() {
    let mut s = State::confirming(&["rget"], 0);
    keys(&mut s, "RgEt");
    assert_eq!(s.typed, b"rget");
    assert!(matches!(enter(&mut s), EventOutcome::Repaint));
    assert_eq!((s.screen, s.starts), (Screen::Writing, 1));
}

#[test]
fn no_single_key_then_enter_starts_anything() {
    for c in (0x20..0x7F).chain([KEY_UP, KEY_DOWN, KEY_BACKSPACE]) {
        let mut s = State::confirming(&["rget"], 0);
        on_confirm_key(&mut s, c);
        assert!(matches!(enter(&mut s), EventOutcome::Idle), "{c:#x}");
        assert_eq!((s.screen, s.starts), (Screen::Confirm, 0), "{c:#x}");
    }
}

#[test]
fn a_wrong_short_or_long_word_starts_nothing() {
    for typed in ["", "rge", "rgex", "rgett", " rget", "rget "] {
        let mut s = State::confirming(&["rget"], 0);
        keys(&mut s, typed);
        assert!(matches!(enter(&mut s), EventOutcome::Idle), "{typed:?}");
        assert_eq!(s.starts, 0, "{typed:?}");
    }
}

#[test]
fn the_word_of_another_disk_starts_nothing() {
    let mut s = State::confirming(&["abcd", "rget"], 0);
    keys(&mut s, "rget");
    assert!(matches!(enter(&mut s), EventOutcome::Idle));
    assert_eq!(s.starts, 0);
}

#[test]
fn enter_waits_for_the_plan() {
    for plan in [None, Some(Err(String::from("too small")))] {
        let mut s = State::confirming(&["rget"], 0);
        s.prepared = plan;
        keys(&mut s, "rget");
        assert!(matches!(enter(&mut s), EventOutcome::Idle));
        assert_eq!(s.starts, 0);
    }
}

#[test]
fn backspace_takes_one_and_the_word_is_at_most_sixteen() {
    let mut s = State::confirming(&["rget"], 0);
    keys(&mut s, "rgex");
    on_confirm_key(&mut s, KEY_BACKSPACE);
    keys(&mut s, "t");
    assert_eq!(s.typed, b"rget");
    keys(&mut s, "abcdefghijklmnopqrstuvwxyz");
    assert_eq!(s.typed.len(), 16);
}
