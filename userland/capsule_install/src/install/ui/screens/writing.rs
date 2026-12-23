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

//! Writing and reading back share one screen: a bar, the byte counts, the
//! rate. The rate is measured from the bytes the driver has acknowledged
//! over the time since the count started, so it is the speed of the disk
//! and not a guess; the toolchain copy, which reads back as it goes,
//! counts on its own.

use nonos_app_skeleton::PaintBuffer;
use nonos_libc::mk_time_millis;

use crate::install::format::{bytes, percent, rate};
use crate::install::state::{Screen, State};
use crate::install::ui::frame::Body;
use crate::install::ui::text::right;
use crate::install::ui::widgets::bar;
use crate::install::ui::{text, theme};

pub fn paint(state: &State, fb: &mut PaintBuffer, b: Body) {
    let Some(job) = state.job.as_ref() else { return };
    let m = &b.m;
    let verifying = state.screen == Screen::Verifying;
    let what = match (verifying, state.updating()) {
        (true, _) => "Reading every sector back and comparing it with what was sent.",
        (false, false) if job.copying => "Copying the toolchains from the stick, each read back.",
        (false, false) => "Writing the boot partition, the store, the disk plan and the table.",
        (false, true) => {
            "Writing the boot partition and the store. The data volume is not touched."
        }
    };
    text::line(fb, b.x, b.y, what, theme::FOREGROUND, m.body_px);

    // The percentage in the lead size, the bar under it, the counts under that.
    let y = b.y + 2 * m.line_h + m.unit;
    let pct = alloc::format!("{}%", percent(job.done, job.total));
    text::line(fb, b.x, y, &pct, theme::TITLE, m.lead_px);
    let colour = if verifying { theme::OK } else { theme::ACCENT };
    let bar_y = y + 5 * m.unit;
    bar(fb, m, b.x, bar_y, b.w, job.done, job.total, colour);

    let now = mk_time_millis().max(0) as u64;
    let elapsed = now.saturating_sub(job.started_ms);
    let counts = alloc::format!("{} of {}", bytes(job.done), bytes(job.total));
    let counts_y = bar_y + m.bar_h + 2 * m.unit;
    text::line(fb, b.x, counts_y, &counts, theme::FOREGROUND, m.body_px);
    let speed = if verifying {
        alloc::format!("{}  read", rate(job.done, elapsed.saturating_sub(job.write_seconds * 1000)))
    } else {
        let counted = job.done.saturating_sub(job.count_from);
        let what = if job.copying { "copy" } else { "write" };
        alloc::format!("{}  {what}", rate(counted, now.saturating_sub(job.count_ms)))
    };
    right(fb, b.x + b.w, counts_y, &speed, theme::MUTED, m.body_px);

    if verifying {
        let done = if state.updating() { "flush done" } else { "table and flush done" };
        let wrote = alloc::format!("written in {} s, {done}", job.write_seconds);
        text::line(fb, b.x, counts_y + m.line_h, &wrote, theme::MUTED, m.body_px);
    }
}
