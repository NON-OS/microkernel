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

//! Any bytes as what a program writes to its terminal, fed in pieces of any
//! size, with resizes, scrolling and replies taken between them. Nothing
//! panics and every feed ends. After each step the screen keeps its size
//! inside the limits, every line on it is as wide as the screen, a row on
//! view reads back as text, the cursor sits on the screen, the history
//! holds no more than the scrollback the terminal was made with, and the
//! answers a program can ask for never pass MAX_REPLY.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_vt::limits::{MAX_COLS, MAX_REPLY, MAX_ROWS, MIN_COLS, MIN_ROWS};
use nonos_vt::term::{Pos, Term};

fn check(t: &Term, scrollback: usize, step: usize) {
    let (cols, rows) = (t.cols(), t.rows());
    assert!((MIN_COLS..=MAX_COLS).contains(&cols) && (MIN_ROWS..=MAX_ROWS).contains(&rows));
    // History lines lose their trailing blanks as they leave the screen
    // (line/trim.rs), so only a view of the screen itself is held to its width.
    let on_screen = t.view_offset() == 0 || t.alt_active();
    for r in 0..rows {
        let width = t.visible_line(r).len();
        assert!(!on_screen || width == cols, "a screen line not as wide as the screen");
    }
    let _ = t.row_text(step % rows);
    let c = t.cursor();
    assert!(c.x < cols && c.y < rows, "the cursor off the screen");
    assert!(t.history_len() <= scrollback, "more history than the scrollback");
    assert!(t.view_offset() <= t.history_len());
}

fuzz_target!(|data: &[u8]| {
    let Some((head, mut rest)) = data.split_first_chunk::<3>() else { return };
    let scrollback = usize::from(head[2]) * 4;
    let mut t = Term::new(usize::from(head[0]), usize::from(head[1]), scrollback);
    check(&t, scrollback, 0);
    let mut step = 0usize;
    // Each step: an op byte, then for a feed a length byte and that many bytes.
    while let Some((&op, tail)) = rest.split_first() {
        rest = tail;
        match op % 8 {
            0 => {
                let (n, tail) = rest.split_first().map_or((0, rest), |(&n, t)| (n, t));
                let (chunk, tail) = tail.split_at(usize::from(n).min(tail.len()));
                t.feed(chunk);
                rest = tail;
            }
            1 => t.resize(usize::from(op >> 3) * 9, usize::from(op >> 4) * 7),
            2 => t.scroll_view(isize::from(op as i8 >> 3)),
            3 => t.scroll_to_bottom(),
            4 => assert!(t.take_replies().len() <= MAX_REPLY, "replies past MAX_REPLY"),
            5 => {
                let (a, b) = (Pos { line: t.first_line(), col: 0 }, t.cursor_pos());
                let _ = t.text_between(a, b, op & 0x80 != 0);
                let _ = t.word_at(b);
            }
            6 => {
                let _ = t.find("a", t.cursor_pos(), op & 0x40 != 0, op & 0x80 != 0);
            }
            _ => t.feed(&[op]),
        }
        step += 1;
        check(&t, scrollback, step);
    }
});
