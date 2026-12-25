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

//! Hyperlink targets against the scrollback's byte bound: a program naming
//! a new long target on every line holds no more than the bound, lines and
//! targets together; a target goes when the last line naming it does; and
//! every link still on screen or in the scrollback names its own target,
//! never a number used again for another.

use nonos_vt::limits::MAX_LINK;
use nonos_vt::{Pos, Term};

/// The Terminal's bound on one tab (capsule_terminal dimensions.rs).
const BOUND: usize = 1536 * 1024;

/// Line `n` of a hostile program: its own target, about two kilobytes, the
/// line's number in it and in the text it links.
fn linked_line(n: usize) -> Vec<u8> {
    let target = format!("https://{n:08}.example/{}", "x".repeat(MAX_LINK - 40));
    format!("\x1b]8;;{target}\x07line {n:08}\x1b]8;;\x07\r\n").into_bytes()
}

/// Every linked cell on screen and in the scrollback: its line's number and
/// the target it names, which must carry the same number.
fn check_links(t: &Term) {
    let cols = t.cols();
    for line in t.first_line()..=t.last_line() {
        let text = t.text_between(Pos { line, col: 0 }, Pos { line, col: cols }, false);
        let Some(n) = text.strip_prefix("line ").map(|s| s.trim().to_string()) else { continue };
        let Some(cells) = t.line_at(line) else { continue };
        let link = cells.cell(0).link;
        if link == 0 {
            continue;
        }
        let target =
            t.link_target(link).unwrap_or_else(|| panic!("line {n}: link {link} names nothing"));
        assert!(target.starts_with(&format!("https://{n}.")), "line {n} names {target:.30}");
    }
}

#[test]
fn a_new_target_on_every_line_holds_no_more_than_the_bound() {
    let mut t = Term::new(120, 40, 3000);
    t.set_history_bytes(BOUND);
    let mut most = 0;
    for n in 0..5000 {
        t.feed(&linked_line(n));
        let held = t.history_bytes() + t.link_bytes();
        most = most.max(held);
        // The newest line may stand past the bound by itself, as ever.
        assert!(held <= BOUND + 8 * 1024, "line {n}: {held} bytes held");
        if n % 250 == 0 {
            check_links(&t);
        }
    }
    check_links(&t);
    println!("most held {most} bytes, {} targets, {} lines kept", t.links_held(), t.history_len());
    assert!(t.links_held() < 1000, "{} targets held", t.links_held());
    assert!(t.history_dropped() > 0, "old lines went to make room");
}

#[test]
fn a_target_goes_with_the_last_line_naming_it() {
    let mut t = Term::new(80, 24, 200);
    for n in 0..50 {
        t.feed(&linked_line(n));
    }
    assert_eq!(t.links_held(), 50);
    assert!(t.link_bytes() > 50 * MAX_LINK - 50 * 64);
    // Plain lines push every linked one out of the scrollback's 200.
    for _ in 0..300 {
        t.feed(b"plain\r\n");
    }
    assert_eq!(t.links_held(), 0, "targets no line names were kept");
    assert_eq!(t.link_bytes(), 0);
}

#[test]
fn a_target_on_screen_stays_while_history_goes() {
    let mut t = Term::new(80, 24, 5);
    t.feed(&linked_line(7));
    // Still on screen, though the scrollback keeps only five lines.
    for _ in 0..10 {
        t.feed(b"x\r\n");
    }
    assert_eq!(t.links_held(), 1, "the line naming it is on screen");
    check_links(&t);
    // Clearing history frees nothing the screen still names; a full reset
    // and history clear frees it.
    t.feed(b"\x1b[3J");
    assert_eq!(t.links_held(), 1);
    t.feed(b"\x1b[2J\x1b[3J");
    assert_eq!(t.links_held(), 0);
}

#[test]
fn a_pen_naming_a_target_keeps_it() {
    let mut t = Term::new(80, 24, 2);
    // Linked text on every line, the link never ended: the lines naming it
    // leave the scrollback, but the pen still names it.
    t.feed(b"\x1b]8;;https://open.example\x07");
    for _ in 0..40 {
        t.feed(b"a\r\n");
    }
    assert_eq!(t.links_held(), 1, "the pen still names it");
    t.feed(b"after\x1b]8;;\x07");
    let link = t.line_at(t.cursor_pos().line).map(|l| l.cell(0).link).unwrap_or(0);
    assert_eq!(t.link_target(link), Some("https://open.example"));
}

#[test]
fn resizing_keeps_each_link_on_its_own_target() {
    let mut t = Term::new(100, 30, 400);
    t.set_history_bytes(BOUND);
    for n in 0..800 {
        t.feed(&linked_line(n));
        if n % 97 == 0 {
            t.resize(40 + n % 90, 10 + n % 30);
            check_links(&t);
        }
    }
    check_links(&t);
    assert!(t.history_bytes() + t.link_bytes() <= BOUND + 8 * 1024);
    // Plain lines push every linked one out: no target is left counted.
    t.feed(b"\x1b[2J");
    for _ in 0..1000 {
        t.feed(b"plain\r\n");
    }
    assert_eq!(t.links_held(), 0, "a resize counted a line twice");
}

#[test]
fn a_lower_bound_drops_lines_and_targets_at_once() {
    let mut t = Term::new(120, 40, 3000);
    for n in 0..1000 {
        t.feed(&linked_line(n));
    }
    assert!(t.link_bytes() > 1 << 20, "no bound yet: every target held");
    t.set_history_bytes(256 << 10);
    let held = t.history_bytes() + t.link_bytes();
    assert!(held <= (256 << 10) + 8 * 1024, "{held} bytes held under a 256 KiB bound");
    check_links(&t);
}

#[test]
fn a_target_that_cannot_fit_is_not_kept() {
    // A bound smaller than the targets the screen alone names: those past it
    // are drawn without a link.
    let mut t = Term::new(200, 40, 100);
    t.set_history_bytes(8 << 10);
    for n in 0..10 {
        let target = format!("https://{n:08}.example/{}", "x".repeat(MAX_LINK - 40));
        t.feed(format!("\x1b]8;;{target}\x07{n}\x1b]8;;\x07 ").as_bytes());
    }
    assert!(t.link_bytes() <= 8 << 10, "{} bytes of targets", t.link_bytes());
    assert!(t.links_held() < 10 && t.links_held() > 0, "{} targets", t.links_held());
}
