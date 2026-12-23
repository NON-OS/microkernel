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

//! Every proof this boot checked, before a disk is chosen: one row each,
//! its state word, what the word rests on, and the short hex of what was
//! proven, so a person compares it against the boot log by eye. A word
//! other than VERIFIED is not a pass, and a question the kernel did not
//! answer reads UNKNOWN, never VERIFIED. The word carries the verdict in
//! letters, so colour is never the only sign.

use nonos_brand::screen::canvas::Canvas;
use nonos_brand::screen::facts::capital;
use nonos_brand::screen::ink::{put, width, Style};
use nonos_brand::screen::lines::flow;
use nonos_brand::screen::theme::{ACCENT, FG, HINT, REFUSED, RULE};

use crate::install::proofs::{rows, Mark, Row};
use crate::install::state::State;

const INTRO: &str = "The bootloader checked the kernel before it ran it. The kernel checked that \
bootloader, and checks every capsule before it starts one.";

pub fn paint(state: &State, cv: &mut Canvas) {
    let l = cv.l;
    let mut y = flow(cv, (l.col_x, l.body_y), l.col_w, INTRO, Style::Hint, HINT) + l.pad;
    for proof in &rows(&state.boot) {
        y = row(cv, y, proof);
    }
}

/// One proof from `y`, on a hairline; returns the y of the next.
fn row(cv: &mut Canvas, y: u32, p: &Row) -> u32 {
    let l = cv.l;
    cv.fill(l.col_x, y, l.col_w, l.hair, RULE);
    let top = y + l.pad / 2;
    let word = p.mark.word();
    let right = l.col_x + l.col_w - width(&l, word, Style::Strong);
    put(cv, l.col_x, top, p.name, Style::Strong, FG);
    put(cv, right, top, word, Style::Strong, tint(p.mark));
    let mut y = top + Style::Strong.step(&l);
    y = flow(cv, (l.col_x, y), l.col_w, &capital(&p.says), Style::Hint, FG);
    if !p.detail.is_empty() {
        y = flow(cv, (l.col_x, y), l.col_w, &p.detail, Style::Code, HINT);
    }
    y + l.pad / 2
}

fn tint(m: Mark) -> u32 {
    match m {
        Mark::Verified => ACCENT,
        Mark::Failed | Mark::NotVerified => REFUSED,
        Mark::SelfReported => FG,
        Mark::NotChecked | Mark::Unknown => HINT,
    }
}
