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

//! Keys are drawn back as typed, and a command runs, and is recorded, once.

use super::super::good::{kinds, received};
use super::wired::Wired;
use super::{holds, screen};
use nsh_wire::EntryBody;

#[test]
fn keys_are_echoed_and_a_whole_command_runs_once() {
    let mut w = Wired::new();
    w.run.user(|c| c.window(60, 20)).expect("window");
    w.act();
    // The client's terminal answers the encoding probe: one column, UTF-8.
    w.keys(b"\x1b[5;2R");
    let (shown, stray) = screen(&w.drawn());
    assert_eq!(shown.last().map(String::as_str), Some("╰─Ø"), "{shown:?}");
    assert!(stray.is_empty(), "{stray:?}");
    for k in [&b"e"[..], b"c", b"h", b"o", b" ", b"h", b"i"] {
        w.keys(k);
    }
    let (shown, _) = screen(&w.drawn());
    assert_eq!(shown.last().map(String::as_str), Some("╰─Ø echo hi"), "each key is drawn back");
    w.keys(b"\r");
    w.keys(b"exit\r");
    let drawn = w.drawn();
    assert!(holds(&drawn, b"\r\nhi\r\n"), "{}", String::from_utf8_lossy(&drawn));
    assert!(w.term.ended());
    let rec = received(&w.run);
    let commands: Vec<_> = kinds(&rec)
        .into_iter()
        .filter_map(|k| match k {
            EntryBody::Command(c) => Some(c.to_vec()),
            _ => None,
        })
        .collect();
    assert_eq!(
        commands,
        [b"echo hi".to_vec(), b"exit".to_vec()],
        "keys are drawn, never recorded as commands"
    );
    assert_eq!(kinds(&rec).last(), Some(&EntryBody::Exit(0)));
}

#[test]
fn a_command_typed_over_lines_is_recorded_as_the_one_line_it_runs() {
    let mut w = Wired::new();
    w.keys(b"\x1b[1;2R");
    w.keys(b"for x in a b\rdo echo it-$x\rdone\r");
    assert!(holds(&w.drawn(), b"it-a\r\nit-b\r\n"));
    w.keys(b"exit\r");
    let rec = received(&w.run);
    assert!(kinds(&rec).contains(&EntryBody::Command(b"for x in a b; do echo it-$x; done")));
}
