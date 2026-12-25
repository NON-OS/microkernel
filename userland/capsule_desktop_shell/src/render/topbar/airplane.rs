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
//! Airplane mode on the menu bar (state/indicators/airplane_text.rs): the
//! words drawn dim just left of what is right of them, and nothing while
//! it is off. Shortened, then dropped, when the bar has no room between the
//! menu titles and them. Status text, not a control: nothing here is
//! hit-tested.

use super::metrics::gap;
use crate::render::layout::menubar_rect;
use crate::render::measure_aa::measure_aa_bytes;
use crate::render::menubar_menu::titles_right;
use crate::render::text_aa::text_aa_bytes;
use crate::render::ui_font::{top_y_centered, STATUS_PX};
use crate::state::indicators::airplane::on;
use crate::state::indicators::airplane_text::fitted;
use crate::state::Context;

/// Draw the words ending a gap left of `right`, and return where the room
/// left of them now ends.
pub(super) fn airplane(ctx: &Context, right: u32) -> u32 {
    let left = titles_right(ctx) + gap();
    let room = right.saturating_sub(left);
    let fits = |words: &[u8]| measure_aa_bytes(words, STATUS_PX) + gap() <= room;
    let words = fitted(on(), fits);
    if words.is_empty() {
        return right;
    }
    let x = right - measure_aa_bytes(words, STATUS_PX) - gap();
    let bar = menubar_rect(ctx.main().0);
    let y = top_y_centered(bar.y, bar.h, STATUS_PX);
    text_aa_bytes(ctx, x, y, words, ctx.palette.text_dim, STATUS_PX);
    x
}
