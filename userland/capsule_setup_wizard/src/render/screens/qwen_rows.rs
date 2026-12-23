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

/*
 * The Qwen step's list: "None for now", then only the tiers that fit this
 * machine, smallest first, one line each with its download and the memory
 * it needs to run. A tier that does not fit is not a row; one line under
 * the list says how many there are, as the store's tier cards do, so the
 * two never disagree about what this machine can run.
 *
 * Where the canvas has room for fewer rows than there are, the list shows
 * a run of them that keeps the chosen row in view, and a line under it
 * says which rows those are; Up and Down reach every one of them.
 */

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::qwen::{label, need_of, For, QwenState, STICK_TIER};
use crate::render::canvas::Canvas;
use crate::render::widgets::rows::{Row, Rows};
use crate::render::widgets::scroll;
use crate::render::widgets::text::{cat, size};

/* Draws the list in at most `room` pixels; returns the y below it. */
pub fn draw(cv: &mut Canvas, q: &QwenState, install: bool, room: u32) -> u32 {
    let l = cv.l;
    let mut text = Vec::new();
    for row in 1..=q.open(install) {
        let Some((tier, bytes)) = q.tier_at(install, row) else { break };
        let (mut s, mut n, mut note) = ([0u8; 24], [0u8; 24], [0u8; 64]);
        let need = core::str::from_utf8(tier).ok().and_then(|t| need_of(t, bytes)).unwrap_or(0);
        let stick: &[u8] = if tier == STICK_TIER.as_bytes() { b", on this stick" } else { b"" };
        let note = cat(&mut note, &[b"needs ", size(need, &mut n), b" to run", stick]);
        text.push((label(tier), Vec::from(size(bytes, &mut s)), Vec::from(note)));
    }
    let mut items = Vec::from([Row { name: b"None for now", ..Row::default() }]);
    items.extend(text.iter().map(|(name, bytes, note)| Row {
        name,
        about: note,
        value: bytes,
        ..Row::default()
    }));
    let at = Rows { row_h: l.tight_h, middle: l.px(270), ..Rows::column(&l) };
    let sel = (q.row(install) as usize).min(items.len() - 1);
    scroll::draw(cv, &at, &items, sel, room).end
}

/* "7 larger tiers need more memory than this computer has", when any do. */
pub fn hidden_line(q: &QwenState, install: bool) -> Option<String> {
    let n = q.hidden(install);
    if n == 0 || q.who(install) == For::NoDisk {
        return None;
    }
    Some(match (n, q.memory) {
        (_, None) => format!("{n} tiers not listed: the memory of this computer could not be read"),
        (1, _) => String::from("1 larger tier needs more memory than this computer has"),
        (n, _) => format!("{n} larger tiers need more memory than this computer has"),
    })
}
