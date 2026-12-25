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

//! A scrollback bounded in bytes as well as in lines: what its lines hold
//! is counted exactly as they come and go, the oldest go first once either
//! bound is passed, the newest always stays, and how many went is counted,
//! so a host can say that older lines are gone.

use nonos_vt::Term;

fn held(t: &Term) -> usize {
    (t.first_line()..t.first_line() + t.history_len() as u64)
        .map(|abs| t.line_at(abs).expect("a kept line").held_bytes())
        .sum()
}

/// `n` lines, each wider than the screen, so each wraps and keeps its width.
fn wide(t: &mut Term, n: usize, cols: usize) {
    for i in 0..n {
        let text = format!("{i:05}{}", "x".repeat(cols * 2));
        t.feed(text.as_bytes());
        t.feed(b"\r\n");
    }
}

#[test]
fn the_byte_bound_holds_and_the_count_is_exact() {
    let mut t = Term::new(80, 24, 3000);
    t.set_history_bytes(64 << 10);
    wide(&mut t, 400, 80);
    assert!(t.history_bytes() <= 64 << 10, "{} bytes", t.history_bytes());
    assert_eq!(t.history_bytes(), held(&t), "every kept line counted, no more");
    assert!(t.history_len() < 400 && t.history_dropped() > 0, "older lines went");
    assert_eq!(
        t.history_dropped() as usize + t.history_len() + 24,
        t.cursor_pos().line as usize + 1,
        "every line that left the screen is kept or counted as dropped"
    );
    // The oldest went: the first line kept that starts one is a later one.
    let first = (t.first_line()..t.first_line() + t.history_len() as u64)
        .map(|abs| t.line_at(abs).expect("kept"))
        .find(|l| l.cell(0).ch.is_ascii_digit())
        .map(|l| (0..5).map(|x| l.cell(x).ch).collect::<String>())
        .expect("a line that starts with its number");
    assert!(first.parse::<u32>().expect("its number") > 0, "{first}");
}

#[test]
fn with_no_byte_bound_only_the_line_bound_drops() {
    let mut t = Term::new(80, 24, 100);
    for i in 0..300 {
        t.feed(format!("{i}\r\n").as_bytes());
    }
    assert_eq!(t.history_len(), 100);
    assert_eq!(t.history_dropped(), 300 + 1 - 24 - 100);
    assert_eq!(t.history_bytes(), held(&t));
}

#[test]
fn a_resize_keeps_the_count_and_the_bound() {
    let mut t = Term::new(120, 24, 3000);
    t.set_history_bytes(96 << 10);
    wide(&mut t, 200, 120);
    for (cols, rows) in [(60, 24), (200, 40), (80, 12)] {
        t.resize(cols, rows);
        assert_eq!(t.history_bytes(), held(&t), "{cols}x{rows}");
        assert!(t.history_bytes() <= 96 << 10, "{cols}x{rows}: {}", t.history_bytes());
    }
}

#[test]
fn a_cleared_scrollback_holds_nothing_and_drops_nothing() {
    let mut t = Term::new(80, 24, 3000);
    t.set_history_bytes(1 << 20);
    wide(&mut t, 50, 80);
    let dropped = t.history_dropped();
    t.feed(b"\x1b[3J");
    assert_eq!((t.history_len(), t.history_bytes()), (0, 0));
    assert_eq!(t.history_dropped(), dropped, "forgetting on request is not dropping");
    // A tighter bound set later takes effect at once.
    wide(&mut t, 50, 80);
    t.set_history_bytes(8 << 10);
    assert!(t.history_bytes() <= 8 << 10 && t.history_len() >= 1);
}

/// What a Terminal tab keeps (3000 rows, 1.5 MB, 96 columns, as
/// capsule_terminal's dimensions.rs says): a character takes a 20-byte
/// cell, so lines of up to 23 characters keep all 3000 rows, of 40 about
/// 1800, and of the screen's width about 800.
#[test]
fn a_terminal_tab_keeps_what_its_bounds_say() {
    assert_eq!(core::mem::size_of::<nonos_vt::Cell>(), 20);
    let kept = |chars: usize| {
        let mut t = Term::new(96, 40, 3000);
        t.set_history_bytes(1536 * 1024);
        let line = format!("{}\r\n", "x".repeat(chars));
        (0..4000).for_each(|_| t.feed(line.as_bytes()));
        t.history_len()
    };
    assert_eq!(kept(23), 3000);
    assert!(kept(24) < 3000);
    assert!((1750..=1900).contains(&kept(40)), "{}", kept(40));
    assert!((750..=850).contains(&kept(96)), "{}", kept(96));
}
