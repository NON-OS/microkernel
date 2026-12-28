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

//! Connecting through a link from the keyboard: Ctrl+L opens the field, a
//! pasted link goes in it, Enter hands a SimpleX link to the core and goes
//! back to the list, and anything else is refused there with words saying
//! why, the field kept for a fix. Esc leaves without connecting.

use crate::fixture::ready;
use crate::key_tests::type_text;
use crate::model::connect::simplex_link;
use crate::model::focus::{Focus, Key};
use crate::model::says::{CONNECTING, NOT_A_LINK};
use crate::proto::cmd::Cmd;

const LINK: &str = "https://smp4.simplex.im/i#qwerty";

#[test]
fn a_pasted_link_is_handed_to_the_core() {
    let mut m = ready();
    m.outbox.clear();
    assert!(m.on_key(Key::Connect));
    assert_eq!(m.focus, Focus::Link);
    m.insert(&format!("  {LINK}\n"));
    assert!(m.on_key(Key::Enter));
    assert_eq!(m.outbox, [Cmd::Connect(LINK.into())]);
    assert_eq!((m.focus, m.notice.as_str()), (Focus::List, CONNECTING));
    assert!(m.link.is_empty());
}

#[test]
fn what_is_no_simplex_link_is_refused_in_the_field() {
    let mut m = ready();
    m.outbox.clear();
    m.on_key(Key::Connect);
    type_text(&mut m, "hello there");
    assert!(m.on_key(Key::Enter));
    assert!(m.outbox.is_empty());
    assert_eq!((m.focus, m.notice.as_str()), (Focus::Link, NOT_A_LINK));
    assert_eq!(m.link, "hello there", "kept, to be fixed");
    assert!(m.on_key(Key::Esc));
    assert_eq!(m.focus, Focus::List);
    assert!(m.outbox.is_empty(), "Esc connects to nothing");
}

#[test]
fn only_the_two_schemes_with_something_after_them_are_links() {
    assert_eq!(simplex_link(LINK).as_deref(), Some(LINK));
    assert_eq!(simplex_link("simplex:/contact#abc").as_deref(), Some("simplex:/contact#abc"));
    for bad in ["https://", "simplex:/", "http://x/i#a", "ftp://x", "https://x/i#a b", ""] {
        assert_eq!(simplex_link(bad), None, "{bad:?}");
    }
}

#[test]
fn typing_in_the_field_goes_to_the_link_not_the_message() {
    let mut m = ready();
    m.on_key(Key::Connect);
    type_text(&mut m, "simplex:/x");
    assert_eq!((m.link.as_str(), m.compose.as_str()), ("simplex:/x", ""));
    assert!(m.on_key(Key::Backspace));
    assert_eq!(m.link, "simplex:/");
}
