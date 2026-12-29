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

//! With no chat open the right pane shows the three ways to begin one as
//! rows, and no message field: typed letters go nowhere, and only a line
//! begun with `/` is written, as a command. A press on a row is held in
//! simplex_screen_proofs tests/press.rs, beside the paint.

use crate::fixture::ready;
use crate::key_tests::type_text;
use crate::model::begin::WAYS;
use crate::model::focus::{Focus, Key};
use crate::model::says::KEYS;
use crate::model::state::Model;
use crate::proto::cmd::Cmd;

/// A model with the chat list read and no chat open.
fn none_open() -> Model {
    let mut m = ready();
    m.selected = None;
    m.focus = Focus::List;
    assert!(m.current().is_none());
    m.outbox.clear();
    m
}

#[test]
fn each_way_is_a_key_of_the_window() {
    assert_eq!(WAYS.map(|w| w.key), [Key::Invite, Key::Address, Key::Connect]);
    for way in &WAYS {
        assert!(KEYS.iter().any(|k| k.starts_with(way.keys)), "{} is under the list", way.keys);
    }
}

#[test]
fn with_no_chat_open_no_message_line_opens() {
    let mut m = none_open();
    assert!(m.begins());
    assert!(!m.on_key(Key::Char('h')));
    assert!(!m.on_key(Key::Tab));
    assert!(!m.on_key(Key::Enter));
    assert_eq!((m.focus, m.compose.as_str()), (Focus::List, ""));
    m.focus = Focus::Compose;
    for ch in "hello".chars() {
        assert!(!m.on_key(Key::Char(ch)), "{ch} goes nowhere");
    }
    assert!(m.compose.is_empty(), "{:?}", m.compose);
    assert!(m.begins(), "the rows stay");
}

#[test]
fn a_line_begun_with_a_slash_is_written_as_a_command() {
    let mut m = none_open();
    type_text(&mut m, "/group friends");
    assert!(!m.begins(), "the line is shown, as a command");
    assert_eq!(m.focus, Focus::Compose);
    assert!(m.on_key(Key::Enter));
    assert_eq!(m.outbox, [Cmd::NewGroup("friends".into())]);
    assert!(m.begins(), "back to the rows");
}

#[test]
fn with_a_chat_open_there_are_no_rows_and_letters_are_a_message() {
    let mut m = ready();
    assert!(m.current().is_some());
    assert!(!m.begins());
    type_text(&mut m, "hi");
    assert_eq!((m.focus, m.compose.as_str()), (Focus::Compose, "hi"));
}
