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

//! The step list: every stage the loader runs, numbered on thin rules like
//! the proofs panel, with its state on the right, under a headline that says
//! what the loader is doing now and a bar of the steps done.

use core::sync::atomic::{AtomicU8, Ordering};

use super::layout::{splash, STEPS};
use super::stage::StageStatus;
mod paint;
use crate::display::fx::clear_region;
use crate::display::gop::is_initialized;
use crate::display::ink::palette::{CYAN, TEXT_3};
use crate::display::ink::{draw_captions, metrics, Style};
use crate::display::version::version_label;
pub use paint::draw_steps;
use paint::{draw_head, draw_row};

const PENDING: u8 = 0;
const RUNNING: u8 = 1;
const DONE: u8 = 2;
const FAILED: u8 = 3;
const UNCHECKED: u8 = 4;

/* The state of each stage, by stage number; 0 (init) is not listed. */
static STATE: [AtomicU8; STEPS as usize + 1] =
    [const { AtomicU8::new(PENDING) }; STEPS as usize + 1];

/// Record the stage state and redraw what it changes.
pub fn set(stage: u8, status: StageStatus) {
    let i = stage as usize;
    if i == 0 || i > STEPS as usize {
        return;
    }
    let v = match status {
        StageStatus::Pending => PENDING,
        StageStatus::Running => RUNNING,
        StageStatus::Success => DONE,
        StageStatus::Unchecked => UNCHECKED,
        StageStatus::Failed => FAILED,
    };
    STATE[i].store(v, Ordering::Relaxed);
    if !is_initialized() || super::ledger::live::on() {
        return;
    }
    if super::quiet::is_quiet() {
        let (done, total, failed) = tally();
        super::quiet::draw_quiet_bar(done, total, failed);
        return;
    }
    draw_row(i);
    draw_head();
    if i == STEPS as usize && tally().0 == STEPS {
        let s = splash();
        let (x, y, w, h) = s.s.frame;
        let mono = metrics(Style::Mono);
        clear_region(x, y + h + mono.line * 2, w, mono.line * 2 + s.u);
        draw_captions(&s.s, b"VERIFIED", CYAN, version_label().as_bytes(), TEXT_3);
    }
}

/// The steps done, of how many, and whether one failed.
pub fn tally() -> (u32, u32, bool) {
    let done = (1..=STEPS as usize).filter(|&i| state(i) == DONE).count() as u32;
    (done, STEPS, (1..=STEPS as usize).any(|i| state(i) == FAILED))
}

fn state(i: usize) -> u8 {
    STATE[i].load(Ordering::Relaxed)
}
