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
//! The work as the agent loop reports it (abi/event_log_agents.md): the
//! What happened, step by step, with the moment of each since the work
//! began: the newest line last and lit, so the eye finds where the run is.

use nonos_app_skeleton::PaintBuffer;
use nonos_city::world::work::Work;
use nonos_toolkit::design::roles::INK as R;

use super::super::style::*;
use super::text::{fit, secs};

pub fn paint(fb: &mut PaintBuffer, work: &Work, (x, y, w, h): (u32, u32, u32, u32)) {
    fb.fill_round(x, y, w, h, px(12), R.surface);
    fb.stroke_round(x, y, w, h, px(12), px(1), R.rule);
    fb.text_ttf((x + pad()) as i32, (y + px(14)) as i32, "What happened", INK, body());
    let Some(start) = work.story.first().map(|s| s.0) else {
        fb.text_ttf((x + pad()) as i32, (y + px(52)) as i32, "Nothing yet", MUTED, small());
        return;
    };
    let row = px(26);
    let fits = (h.saturating_sub(px(56)) / row).max(1) as usize;
    let first = work.story.len().saturating_sub(fits);
    let last = work.story.len() - 1;
    let when_w = px(70);
    for (i, (t, line)) in work.story.iter().enumerate().skip(first) {
        let ly = y + px(50) + (i - first) as u32 * row;
        let newest = i == last;
        if newest {
            let bw = w.saturating_sub(px(12));
            fb.fill_round(x + px(6), ly - px(4), bw, row - px(2), px(6), R.select);
        }
        let when = alloc::format!("+{}", secs(t.saturating_sub(start)));
        fb.text_ttf((x + pad()) as i32, ly as i32, &when, MUTED, small());
        let room = w.saturating_sub(2 * pad() + when_w) as i32;
        let tone = if newest { ACCENT } else { INK };
        let text = fit(fb, line, room, small());
        fb.text_ttf((x + pad() + when_w) as i32, ly as i32, &text, tone, small());
    }
}
