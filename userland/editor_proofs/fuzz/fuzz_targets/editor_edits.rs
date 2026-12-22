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
//! Any run of edits on the editor's buffer: typing, Backspace, Delete, a
//! caret moved anywhere, a selection, indent and dedent, raw splices, undo
//! and redo. Nothing panics; the caret and the anchor stay in the text; an
//! undo that a redo follows leaves the text as it was; while history was
//! never cut, undoing every step gives back the empty file, clean; and the
//! highlighter names each byte of whatever text results.

#![no_main]

use editor_proofs::highlight::classify;
use editor_proofs::state::{State, CAPACITY};
use libfuzzer_sys::fuzz_target;

/// Steps of history the editor keeps before it cuts the oldest.
const KEPT: usize = 400;

fn text(s: &State) -> Vec<u8> {
    s.buf[..s.len].to_vec()
}

fn at(s: &State, hi: u8, lo: u8) -> usize {
    usize::from(u16::from_be_bytes([hi, lo])) % (s.len + 1)
}

fuzz_target!(|data: &[u8]| {
    let mut s = State::new();
    let mut whole = true;
    for op in data.chunks_exact(4).take(96) {
        match op[0] % 10 {
            0 => drop(s.type_bytes(&op[1..])),
            1 => drop(s.backspace()),
            2 => drop(s.delete_forward()),
            3 => (s.caret, s.sel_anchor) = (at(&s, op[1], op[2]), None),
            4 => s.sel_anchor = Some(at(&s, op[1], op[2])),
            5 => drop(s.indent_selection()),
            6 => drop(s.dedent_selection()),
            7 => drop(s.apply_edit(at(&s, op[1], 0), usize::from(op[2] % 8), &op[3..])),
            8 => {
                let before = text(&s);
                if s.undo() {
                    assert!(s.redo(), "a step undone can be redone");
                    assert_eq!(text(&s), before, "undo then redo");
                }
            }
            _ => drop(s.redo()),
        }
        assert!(s.len <= CAPACITY && s.caret <= s.len, "caret {} in {}", s.caret, s.len);
        assert!(s.sel_anchor.map_or(true, |a| a <= s.len), "anchor in the text");
        whole &= s.undo.len() < KEPT;
    }
    assert_eq!(classify(&s.buf[..s.len]).len(), s.len, "a token for every byte");
    while s.undo() {}
    if whole {
        assert_eq!(s.len, 0, "every step undone is the empty file");
        assert!(!s.dirty, "and it is clean");
    }
});
