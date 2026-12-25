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

//! The machine's heat on the menu bar (state/indicators/heat_text.rs): the
//! words drawn in the warning colour just left of the status cluster, the
//! tray's labels left of them, and nothing while every zone is under its
//! marks. Shortened, then dropped, when the bar has no room between the menu
//! titles and the cluster (`heat_text::fitted`). Status text, not a control:
//! nothing here is hit-tested.

use super::metrics::gap;
use crate::render::layout::menubar_rect;
use crate::render::measure_aa::measure_aa_bytes;
use crate::render::menubar_menu::titles_right;
use crate::render::text_aa::text_aa_bytes;
use crate::render::ui_font::{top_y_centered, STATUS_PX};
use crate::state::indicators::battery;
use crate::state::indicators::heat_text::{fitted, LABEL_MAX};
use crate::state::Context;

/// Draw the heat ending a gap left of `right`, the status cluster, and
/// return where the tray's room now ends.
pub(super) fn heat(ctx: &Context, right: u32) -> u32 {
    let left = titles_right(ctx) + gap();
    let room = right.saturating_sub(left);
    let fits = |words: &[u8]| measure_aa_bytes(words, STATUS_PX) + gap() <= room;
    let mut buf = [0u8; LABEL_MAX];
    let n = fitted(battery::heat(), fits, &mut buf);
    if n == 0 {
        return right;
    }
    let x = right - measure_aa_bytes(&buf[..n], STATUS_PX) - gap();
    let bar = menubar_rect(ctx.main().0);
    let y = top_y_centered(bar.y, bar.h, STATUS_PX);
    text_aa_bytes(ctx, x, y, &buf[..n], ctx.palette.warn, STATUS_PX);
    x
}
