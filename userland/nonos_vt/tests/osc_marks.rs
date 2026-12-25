// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! OSC 8 links keep their URI as sent and one number per URI, up to the
//! table's cap; prompt marks are kept up to theirs; Ctrl with a capital
//! letter sends that letter's control byte.

use nonos_vt::input::{encode_key, Key, Mods};
use nonos_vt::limits::{MAX_LINKS, MAX_PROMPT_MARKS};
use nonos_vt::{Modes, Term};

fn link_at(t: &Term, col: usize) -> u16 {
    t.line_at(t.first_line()).expect("the top line").cells[col].link
}

#[test]
fn a_link_keeps_its_uri_and_its_number() {
    let mut t = Term::new(10, 2, 0);
    t.feed(b"\x1b]8;;https://a.b\x07x\x1b]8;;\x07y\x1b]8;;https://a.b\x07z");
    let first = link_at(&t, 0);
    assert_eq!(t.link_target(first), Some("https://a.b"));
    assert_eq!(link_at(&t, 1), 0, "8;; ends the link");
    assert_eq!(link_at(&t, 2), first, "the same uri keeps its number");
}

#[test]
fn the_link_table_stops_at_its_cap() {
    // A screen with a cell for every target, so each stays named.
    let mut t = Term::new(64, 17, 0);
    for i in 0..MAX_LINKS {
        t.feed(format!("\x1b]8;;u{i}\x07x").as_bytes());
    }
    t.feed(b"\x1b[H\x1b]8;;one-more\x07x");
    assert_eq!(link_at(&t, 0), 0, "past the cap a link is dropped");
}

#[test]
fn a_target_no_cell_names_makes_room_at_the_cap() {
    let mut t = Term::new(10, 2, 0);
    for i in 0..MAX_LINKS {
        t.feed(format!("\x1b]8;;u{i}\x07x").as_bytes());
    }
    t.feed(b"\x1b[H\x1b]8;;one-more\x07x");
    assert_eq!(t.link_target(link_at(&t, 0)), Some("one-more"), "overwritten targets were freed");
}

#[test]
fn prompt_marks_stop_at_their_cap() {
    let mut t = Term::new(10, 2, MAX_PROMPT_MARKS + 10);
    for _ in 0..MAX_PROMPT_MARKS + 1 {
        t.feed(b"\x1b]133;A\x07$\r\n");
    }
    assert_eq!(t.prompt_lines().count(), MAX_PROMPT_MARKS);
}

#[test]
fn ctrl_with_a_capital_sends_its_control_byte() {
    let ctrl = Mods { shift: true, alt: false, ctrl: true };
    let mut v = Vec::new();
    encode_key(Key::Char('A'), ctrl, &Modes::default(), &mut v);
    assert_eq!(v, [1]);
}
