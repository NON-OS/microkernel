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

//! An interrupt and Ctrl-D, and typed controls that are never sent back.

use super::super::good::{kinds, received};
use super::wired::Wired;
use super::{holds, screen};
use nsh_wire::{EntryBody, Signal};

#[test]
fn an_interrupt_gives_up_the_line_and_ctrl_d_ends_the_session() {
    let mut w = Wired::new();
    w.keys(b"\x1b[1;2R");
    w.keys(b"echo never");
    w.run.user(|c| c.signal(Signal::Interrupt)).expect("signal");
    w.act();
    let (shown, _) = screen(&w.drawn());
    assert!(shown.iter().any(|l| l == "╰─Ø echo never^C"), "{shown:?}");
    w.keys(b"\x04");
    assert!(w.term.ended());
    let rec = received(&w.run);
    assert!(!kinds(&rec).iter().any(|k| matches!(k, EntryBody::Command(_))), "nothing ran");
    assert_eq!(kinds(&rec).last(), Some(&EntryBody::Exit(0)));
}

#[test]
fn nothing_the_client_types_is_sent_back_as_a_control() {
    let mut w = Wired::new();
    w.keys(b"\x1b[1;2R");
    let before = w.drawn().len();
    w.keys(b"\x1b[200~\x1b]0;title\x07\x1b[2J\x1b[201~");
    let drawn = w.drawn()[before..].to_vec();
    assert!(!holds(&drawn, b"\x1b]0;"), "an OSC typed is not sent");
    assert!(!holds(&drawn, b"\x07"), "a bell typed is not sent");
    let (shown, stray) = screen(&w.drawn());
    assert_eq!(shown.last().map(String::as_str), Some("╰─Ø ^[]0;title^G^[[2J"));
    assert!(stray.is_empty(), "{stray:?}");
}
