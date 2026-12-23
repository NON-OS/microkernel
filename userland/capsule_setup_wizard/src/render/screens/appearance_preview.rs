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
 * The right of the Appearance step: the highlighted wallpaper as large as
 * the canvas allows, and under it what is kept and what keeping means.
 */

use alloc::format;

use nonos_policy_proto::wallpaper_labels::WALLPAPER_LABELS;
use nonos_policy_proto::wallpapers_kept::kept;

use crate::render::canvas::Canvas;
use crate::render::ink::{latin1, Style};
use crate::render::theme::{FG, HINT, RULE};
use crate::render::widgets::lines::flow;
use crate::state::Context;
use nonos_brand::screen::picture;

const NO_PICTURE: &str = "There is no picture of it to show on this boot.";
const KEEPING: &str =
    "The desktop reads only the wallpapers you keep. Settings changes this later.";

pub fn draw(cv: &mut Canvas, ctx: &Context) {
    let l = cv.l;
    let x = l.col_x + l.px(524);
    let w = l.width.saturating_sub(l.edge + x).min(l.px(960));
    let h = w * 9 / 16;
    let sel = ctx.wall_sel as usize;
    match ctx.previews.get(ctx.wall_sel) {
        Some(Some(px)) => picture::draw(cv, px, (x, l.body_y), (w, h)),
        // Still being read, or not in the store of this boot.
        seen => {
            cv.fill(x, l.body_y, w, h, RULE);
            if seen.is_some() {
                let at = (x + l.gap, l.body_y + l.gap);
                flow(cv, at, w - 2 * l.gap, NO_PICTURE, Style::Hint, FG);
            }
        }
    }
    let y = l.body_y + h + l.gap;
    let name = latin1(WALLPAPER_LABELS.get(sel).copied().unwrap_or(b""));
    let state = match (ctx.wall_desktop == ctx.wall_sel, kept(ctx.walls_kept, ctx.wall_sel)) {
        (true, _) => "for the desktop",
        (false, true) => "kept",
        (false, false) => "not kept",
    };
    let (count, all) = (ctx.walls_kept.count_ones(), WALLPAPER_LABELS.len());
    let said = format!("{name}, {state}. {count} of {all} kept.");
    let y = flow(cv, (x, y), w, &said, Style::Strong, FG);
    flow(cv, (x, y + l.px(4)), w, KEEPING, Style::Hint, HINT);
}
