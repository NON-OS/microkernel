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

//! One quiet line on a bare desktop, saying where to begin: centred at the
//! foot of the main display's desk, as the bar is on it, under every window,
//! on a tile as the desktop's entries are so it reads on any wallpaper. It is
//! drawn only while no window is open, so the first window takes it away;
//! the shell draws the whole frame again when that changes
//! (server/wm_notify_track.rs).

use super::metrics::bottom_reserve;
#[cfg(feature = "desktop-dock")]
use super::pill::pill_vpad;
use super::pill::{pill_h, pill_pad};
use crate::render::layout::Rect;
use crate::render::measure_aa::measure_aa;
use crate::render::palette;
use crate::render::text_aa::text_aa;
use crate::render::ui_font::{top_y_centered, LABEL_PX};
use crate::server::trusted_band::wants_band;
use crate::state::trusted_rule::opens_terminal;
use crate::state::Context;

/// The line: the chord that opens the Terminal, and where the other apps are.
#[cfg(not(feature = "desktop-dock"))]
pub const BEGIN_WORDS: &str =
    "Ctrl+Alt+T opens the Terminal, and Go in the menu bar opens the other apps";
#[cfg(feature = "desktop-dock")]
pub const BEGIN_WORDS: &str =
    "Ctrl+Alt+T opens the Terminal, and the dock below opens the other apps";

/// Whether the desk says where to begin: while no window is open.
pub fn bare(ctx: &Context) -> bool {
    !ctx.taskbar.open.contains(&true)
}

/// Whether a window opened or closed on a desk that was `was_bare` before
/// it changed what the desk shows: the first window opened or the last one
/// closed. The desk is drawn under every part frame's band alone, and the
/// line sits outside the dock's and the menubar's, so the shell shows the
/// whole frame then (server/wm_notify_track.rs).
pub fn shows_whole(was_bare: bool, ctx: &Context) -> bool {
    was_bare != bare(ctx)
}

/// Where the line's tile goes on the desk, None while a window is open, and
/// while a prompt or the hidden screen holds the keys and the shell does not
/// answer the chord the line names (state/trusted_rule.rs).
/// With no dock it is centred in the room kept at the foot, below every
/// entry; with the dock it sits just above that room, clear of the dock.
pub fn begin_rect(ctx: &Context) -> Option<Rect> {
    let answers = opens_terminal(wants_band(ctx));
    if !(bare(ctx) && answers) {
        return None;
    }
    let (mw, mh) = ctx.main();
    let w = (measure_aa(BEGIN_WORDS, LABEL_PX) + pill_pad() * 2).min(mw);
    let h = pill_h();
    let foot = mh.saturating_sub(bottom_reserve());
    #[cfg(not(feature = "desktop-dock"))]
    let y = foot + bottom_reserve().saturating_sub(h) / 2;
    #[cfg(feature = "desktop-dock")]
    let y = foot.saturating_sub(h + pill_vpad());
    Some(Rect { x: (mw - w) / 2, y, w, h })
}

/// The line drawn, when the desk is bare.
pub fn paint_begin(ctx: &Context) {
    let Some(r) = begin_rect(ctx) else { return };
    crate::render::panel::round_fill(ctx, r, palette::R_TILE, ctx.palette.icon_scrim);
    let x = r.x + pill_pad();
    let y = top_y_centered(r.y, r.h, LABEL_PX);
    text_aa(ctx, x, y, BEGIN_WORDS, ctx.palette.text_dim, LABEL_PX);
}
