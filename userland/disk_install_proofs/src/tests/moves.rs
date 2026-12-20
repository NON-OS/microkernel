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

//! Moving between update and erase clears the word and plans again;
//! Escape forgets the word and the plan; a refused start says why.

use nonos_app_skeleton::{EventOutcome, KEY_DOWN, KEY_ESC, KEY_UP};

use super::event::confirm::on_confirm_key;
use super::keys::{enter, keys};
use super::state::{Choice, Screen, State};

#[test]
fn moving_between_update_and_erase_clears_the_word_and_plans_again() {
    let mut s = State::confirming(&["rget"], 0);
    s.update_offered = true;
    keys(&mut s, "rget");
    on_confirm_key(&mut s, KEY_UP);
    assert_eq!((s.choice, s.typed.len(), s.replans), (Choice::Update, 0, 1));
    on_confirm_key(&mut s, KEY_UP);
    assert_eq!(s.replans, 1, "the same row plans nothing");
    keys(&mut s, "rget");
    on_confirm_key(&mut s, KEY_DOWN);
    assert_eq!((s.choice, s.typed.len(), s.replans), (Choice::Erase, 0, 2));
    assert!(matches!(enter(&mut s), EventOutcome::Idle));
    assert_eq!(s.starts, 0);
}

#[test]
fn up_and_down_keep_the_word_where_no_update_is_offered() {
    let mut s = State::confirming(&["rget"], 0);
    keys(&mut s, "rget");
    on_confirm_key(&mut s, KEY_UP);
    assert_eq!((s.typed.as_slice(), s.replans), (&b"rget"[..], 0));
}

#[test]
fn escape_forgets_the_word_and_the_plan() {
    let mut s = State::confirming(&["rget"], 0);
    s.keep = Some(());
    keys(&mut s, "rget");
    on_confirm_key(&mut s, KEY_ESC);
    assert_eq!((s.screen, s.typed.len()), (Screen::Disks, 0));
    assert!(s.prepared.is_none() && s.keep.is_none());
}

#[test]
fn a_refused_start_shows_why_and_writes_nothing() {
    let mut s = State::confirming(&["rget"], 0);
    s.start_refusal = Some(String::from("no image"));
    keys(&mut s, "rget");
    enter(&mut s);
    assert_eq!((s.screen, s.notice.as_deref()), (Screen::Failed, Some("no image")));
}
