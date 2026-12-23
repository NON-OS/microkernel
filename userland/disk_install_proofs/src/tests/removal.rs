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

//! Removing NØNOS takes the same word as an install: only the whole word of
//! the chosen disk, then Enter, with its table read and allowing a removal,
//! starts it, and the next screen is Done. Up and Down offer nothing else,
//! and Escape forgets the check with the word.

use nonos_app_skeleton::{EventOutcome, KEY_DOWN, KEY_ESC, KEY_UP};

use super::event::confirm::on_confirm_key;
use super::keys::{enter, keys};
use super::state::{Choice, Screen, State};

#[test]
fn the_word_then_enter_removes_and_shows_done() {
    let mut s = State::removing_from(&["rget"], 0);
    keys(&mut s, "RGET");
    assert!(matches!(enter(&mut s), EventOutcome::Repaint));
    assert_eq!((s.screen, s.starts), (Screen::Done, 1));
}

#[test]
fn a_wrong_word_or_a_refused_table_removes_nothing() {
    for (typed, table) in
        [("rge", Some(Ok(()))), ("rget", Some(Err("shared".into()))), ("rget", None)]
    {
        let mut s = State::removing_from(&["rget"], 0);
        s.removal = table;
        keys(&mut s, typed);
        assert!(matches!(enter(&mut s), EventOutcome::Idle), "{typed:?}");
        assert_eq!((s.screen, s.starts), (Screen::Confirm, 0), "{typed:?}");
    }
}

#[test]
fn up_and_down_offer_nothing_while_removing() {
    let mut s = State::removing_from(&["rget"], 0);
    s.update_offered = true;
    keys(&mut s, "rget");
    on_confirm_key(&mut s, KEY_UP);
    on_confirm_key(&mut s, KEY_DOWN);
    assert_eq!((s.choice, s.typed.as_slice(), s.replans), (Choice::Remove, &b"rget"[..], 0));
}

#[test]
fn escape_forgets_the_removal_check() {
    let mut s = State::removing_from(&["rget"], 0);
    keys(&mut s, "rget");
    on_confirm_key(&mut s, KEY_ESC);
    assert_eq!((s.screen, s.typed.len()), (Screen::Disks, 0));
    assert!(s.removal.is_none());
    assert_eq!(s.choice, Choice::Erase, "the next disk is not asked about a removal");
}
