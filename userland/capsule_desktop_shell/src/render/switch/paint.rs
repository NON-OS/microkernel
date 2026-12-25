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
//! Paint the switcher's strip while a run of Alt+Tab presses is up.

use alloc::string::String;
use alloc::vec::Vec;
use nonos_libc::mk_uptime_ms;

use super::face::{face, name, Face};
use super::geometry::{
    caption, caption_lines, cell, cell_h, cell_w, first, fits, panel, panel_w, PAD, TILE,
};
use crate::render::launchpad::gen_icon;
use crate::render::layout::Rect;
use crate::render::measure_aa::measure_aa;
use crate::render::off_tile::tile_icon;
use crate::render::palette;
use crate::render::panel::{panel as ring, shadow_panel};
use crate::render::text_aa::text_aa;
use crate::render::ui_font::{line_h, px, valid_str, UI_PX};
use crate::state::{Context, LAUNCHER_APPS};
use nonos_toolkit::theme::derive::opaque;
use nonos_toolkit::widgets::text as cut;

/// The strip as it stands: its panel, how many windows it shows and how
/// wide each cell is, and its caption's lines. None when no run is live or
/// no cell fits.
fn layout(ctx: &Context) -> Option<(Rect, usize, u32, Vec<String>)> {
    let run = ctx.switch.session.as_ref().filter(|s| s.live(mk_uptime_ms()))?;
    let (windows, at) = run.shown();
    let widest = windows.iter().map(|&w| measure_aa(name(ctx, w), UI_PX)).max().unwrap_or(0);
    let cw = cell_w(widest);
    let shown = fits(ctx.width, windows.len(), cw);
    if shown == 0 {
        return None;
    }
    let words = caption(name(ctx, windows[at]), at, windows.len());
    let lines = caption_lines(&words, panel_w(ctx.width, shown, cw));
    Some((panel(ctx.width, ctx.height, shown, lines.len(), cw), shown, cw, lines))
}

/// Everything the strip puts on the screen: its panel and the shadow drawn
/// round it (render/panel.rs shadow_spread, and a pixel for rounding), cut
/// to the screen. None when it is not up.
pub fn strip_area(ctx: &Context) -> Option<Rect> {
    let (p, ..) = layout(ctx)?;
    let spread = crate::render::panel::shadow_spread() + 1;
    let (x, y) = (p.x.saturating_sub(spread), p.y.saturating_sub(spread));
    let x1 = (p.x + p.w + spread).min(ctx.width);
    let y1 = (p.y + p.h + spread).min(ctx.height);
    Some(Rect { x, y, w: x1.saturating_sub(x), h: y1.saturating_sub(y) })
}

pub fn paint_switcher(ctx: &Context) {
    let Some((p, shown, cw, lines)) = layout(ctx) else { return };
    let Some(run) = ctx.switch.session.as_ref() else { return };
    let (windows, at) = run.shown();
    let k = ctx.palette;
    shadow_panel(ctx, p, palette::R_CARD, opaque(k.panel), k.line);
    let from = first(at, shown);
    for (i, &w) in windows.iter().enumerate().skip(from).take(shown) {
        let c = cell(p, i - from, cw);
        if i == at {
            ring(ctx, c, palette::R_TILE, k.accent_hover, k.accent);
        }
        let (x, y, size) = (c.x + (c.w - px(TILE)) / 2, c.y + px(10), px(TILE));
        let label = match face(ctx, w) {
            Face::App(a) => {
                tile_icon(ctx, x, y, &LAUNCHER_APPS[a], size);
                LAUNCHER_APPS[a].label
            }
            Face::Named(name) => {
                gen_icon::draw(ctx, x, y, size, name);
                name
            }
        };
        let fg = if i == at { k.text } else { k.text_dim };
        let room = c.w.saturating_sub(px(12)) as i32;
        let text = cut::clip_by(valid_str(label), room, |t| measure_aa(t, UI_PX) as i32);
        let tx = c.x + c.w.saturating_sub(measure_aa(text, UI_PX)) / 2;
        text_aa(ctx, tx, y + size + px(10), text, fg, UI_PX);
    }
    let top = p.y + px(PAD) + cell_h() + px(8);
    for (i, line) in lines.iter().enumerate() {
        let tx = p.x + p.w.saturating_sub(measure_aa(line, UI_PX)) / 2;
        text_aa(ctx, tx, top + i as u32 * line_h(UI_PX), line, k.text, UI_PX);
    }
}
