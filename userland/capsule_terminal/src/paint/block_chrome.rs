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

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;

use super::block_meta::draw_meta;
use super::metrics::Metrics;
use super::shade::elevate;
use super::vt::Area;
use crate::term::block::Status;
use crate::term::state::State;
use crate::term::theme::types::Theme;

const STRIPE_W: u32 = 3;
const STRIPE_GAP: u32 = 8;

pub fn draw_block_chrome(
    state: &State,
    fb: &mut PaintBuffer,
    a: &Area,
    top: u64,
    m: &Metrics,
    t: &Theme,
) {
    let (ox, oy, max_x, max_y) = (a.x, a.y, a.max_x, a.max_y);
    let last = state.scrollback.vt.cursor_pos().line;
    for row in 0.. {
        let y = crate::layout::row_top(row as u32, oy, m.lh);
        if y + m.lh > max_y {
            break;
        }
        let abs = top + row as u64;
        if abs > last {
            break;
        }
        let (idx, status) = match block_for(state, abs) {
            Some(v) => v,
            None => continue,
        };
        // Alternating block shades derived from the theme background, so the
        // command zebra stays subtle on any profile instead of a fixed dark.
        let tint = if idx % 2 == 0 { elevate(t.bg, 5) } else { elevate(t.bg, 13) };
        fb.fill_rect(ox, y, max_x.saturating_sub(ox), m.lh, tint);
        let stripe = match status {
            Status::Ok => t.ok,
            Status::Err => t.err,
            Status::Running => t.run,
        };
        let s = scale();
        fb.fill_rect(ox.saturating_sub(s.px(STRIPE_GAP)), y, s.px(STRIPE_W), m.lh, stripe);
        if let Some(b) = state.block_at(abs) {
            if b.start_abs == abs {
                let vt = &state.scrollback.vt;
                let cells = vt.line_at(abs).map_or(0, |l| l.content_len() as u32);
                draw_meta(fb, b, stripe, y, (ox + cells * m.adv, max_x), t);
            }
        }
    }
}

fn block_for(state: &State, abs: u64) -> Option<(usize, Status)> {
    let b = state.block_at(abs)?;
    let idx = state.blocks.iter().position(|x| x.start_abs == b.start_abs)?;
    Some((idx, b.status))
}
