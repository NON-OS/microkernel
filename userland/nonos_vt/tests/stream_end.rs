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

//! What a program leaves open when it ends: `reset_parser` drops any
//! sequence or string unread, so the next text is drawn as text and the
//! cut-off sequence does nothing. Each seed of the corpus, cut at every
//! byte, is followed by plain text that must show.

#[path = "support/corpus.rs"]
mod corpus;

use nonos_vt::Term;

fn ends_then_shows(cut: &[u8], what: &str) {
    let mut t = Term::new(60, 10, 20);
    t.feed(cut);
    t.reset_parser();
    // The next plain byte is drawn on the cursor's row, or the next when the
    // cursor waited at the edge to wrap (after a joiner it joins the cell
    // before): never swallowed by what was left open. Z is the same in every
    // character set.
    let c = t.cursor();
    t.feed(b"Z");
    let below = (c.y + 1).min(t.rows() - 1);
    let shown = t.row_text(c.y).contains('Z') || t.row_text(below).contains('Z');
    assert!(shown, "{what}: {:?}", t.screen_text());
}

#[test]
fn a_string_left_open_is_dropped_unread() {
    let mut t = Term::new(40, 4, 0);
    t.feed(b"\x1b]0;half a tit");
    t.reset_parser();
    t.feed(b"shown");
    assert_eq!(t.title(), "", "the cut-off title was not set");
    assert!(t.row_text(0).starts_with("shown"), "{:?}", t.row_text(0));
    // A DCS, an APC and a CSI left open go the same way.
    for open in [&b"\x1bP+q54"[..], b"\x1b_ignored", b"\x1b[38;5"] {
        let mut t = Term::new(40, 4, 0);
        t.feed(open);
        t.reset_parser();
        t.feed(b"text");
        assert!(t.row_text(0).starts_with("text"), "{open:?}: {:?}", t.row_text(0));
    }
}

#[test]
fn a_character_cut_short_shows_as_a_replacement() {
    let mut t = Term::new(40, 4, 0);
    t.feed(&[b'a', 0xE2, 0x82]);
    t.reset_parser();
    t.feed(b"b");
    assert!(t.row_text(0).starts_with("a\u{FFFD}b"), "{:?}", t.row_text(0));
}

#[test]
fn every_seed_cut_at_every_byte_lets_the_next_text_show() {
    for (n, seed) in corpus::seeds().iter().enumerate() {
        for cut in 0..=seed.len() {
            ends_then_shows(&seed[..cut], &format!("seed {n} cut at {cut}"));
        }
    }
}
