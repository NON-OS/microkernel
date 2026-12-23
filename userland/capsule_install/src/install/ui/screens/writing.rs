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

//! Writing and reading back share one screen: the disk, the percentage, a
//! bar, the byte counts and the rate. The bar shows bytes that have reached
//! the driver, so it never runs ahead of the disk, and the rate is measured
//! from them over the time since the count started, not guessed; the copy
//! of the toolchains, which reads back as it goes, counts on its own.

use alloc::format;
use alloc::string::String;

use nonos_brand::screen::canvas::Canvas;
use nonos_brand::screen::ink::{put, width, Style};
use nonos_brand::screen::lines::flow;
use nonos_brand::screen::theme::{ACCENT, FG, HINT, RULE};
use nonos_libc::mk_time_millis;

use crate::install::format::{bytes, percent, rate};
use crate::install::state::{Screen, State};
use crate::install::ui::disk::{name_and_size, place};

const INSTALLING: &str = "Writing the boot partition, the store, the disk plan and the table.";
const COPYING: &str = "Copying the toolchains from the stick, each read back.";
const COPYING_UPDATE: &str = "Copying the toolchains from the stick, each read back, before the system. Your data volume is not touched.";
const UPDATING: &str = "Writing the boot partition and the store. Your data volume is not touched.";
const COMPARING: &str = "Every sector is read back and compared with what was sent.";

pub fn paint(state: &State, cv: &mut Canvas) {
    let Some(job) = state.job.as_ref() else { return };
    let l = cv.l;
    let verifying = state.screen == Screen::Verifying;
    let mut y = l.body_y;
    if let Some(d) = state.selected_disk() {
        y = flow(cv, (l.col_x, y), l.col_w, &name_and_size(d), Style::Lead, FG);
        y = flow(cv, (l.col_x, y), l.col_w, &place(d), Style::Hint, HINT) + l.gap;
    }
    let pct = format!("{}%", percent(job.done, job.total));
    put(cv, l.col_x, y, &pct, Style::Title, FG);
    y += Style::Title.step(&l) + l.pad;
    let h = l.px(12).max(4);
    let done = u64::from(l.col_w).saturating_mul(job.done.min(job.total)) / job.total.max(1);
    cv.fill(l.col_x, y, l.col_w, h, RULE);
    cv.fill(l.col_x, y, done as u32, h, ACCENT);
    y += h + l.pad;

    let now = mk_time_millis().max(0) as u64;
    let elapsed = now.saturating_sub(job.started_ms);
    let counts = format!("{} of {}", bytes(job.done), bytes(job.total));
    put(cv, l.col_x, y, &counts, Style::Body, FG);
    let speed = if verifying {
        format!("{} read", rate(job.done, elapsed.saturating_sub(job.write_seconds * 1000)))
    } else {
        let counted = job.done.saturating_sub(job.count_from);
        let rate = rate(counted, now.saturating_sub(job.count_ms));
        format!("{rate} {}", if job.copying { "copied" } else { "written" })
    };
    let right = l.col_x + l.col_w - width(&l, &speed, Style::Body);
    put(cv, right, y, &speed, Style::Body, HINT);
    y += Style::Body.step(&l) + l.gap;

    let what = match (verifying, state.updating()) {
        (false, false) if job.copying => String::from(COPYING),
        (false, false) => String::from(INSTALLING),
        (false, true) if job.copying => String::from(COPYING_UPDATE),
        (false, true) => String::from(UPDATING),
        (true, false) => {
            format!("Written in {} s, table and flush done. {COMPARING}", job.write_seconds)
        }
        (true, true) => format!("Written in {} s, flush done. {COMPARING}", job.write_seconds),
    };
    flow(cv, (l.col_x, y), l.col_w, &what, Style::Hint, HINT);
}
