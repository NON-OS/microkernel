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

//! Where the status cluster and the magnifier in it start, from the widths
//! of what the cluster holds (`search_box`). With no dock there is no
//! Launchpad and so no magnifier, and the cluster holds no room for one.

#[cfg(feature = "desktop-dock")]
use super::glyph_w::search_glyph_w;
use super::glyph_w::{net_glyph_w, search_slot_w};
use super::metrics::{gap, right_margin};
use super::search_box::{battery_w, sound_w};
use crate::render::layout::menubar_rect;
use crate::render::measure_aa::measure_aa_bytes;
#[cfg(feature = "desktop-dock")]
use crate::render::ui_font::glyph_scale;
use crate::render::ui_font::STATUS_PX;
use crate::state::Context;

pub(super) fn total(btext: &[u8], sound: u32, when: &[u8]) -> u32 {
    battery_w(btext)
        + sound
        + net_glyph_w()
        + gap()
        + search_slot_w()
        + measure_aa_bytes(when, STATUS_PX)
}

/// Where the status cluster starts, or None when the bar has no room for it.
pub(super) fn cluster_x(ctx: &Context, btext: &[u8], when: &[u8]) -> Option<u32> {
    let bar = menubar_rect(ctx.main().0);
    let span = total(btext, sound_w(ctx.readings.volume), when);
    if bar.w <= span + right_margin() {
        return None;
    }
    Some(bar.x + bar.w - right_margin() - span)
}

#[cfg(feature = "desktop-dock")]
pub(super) fn search_box(ctx: &Context, btext: &[u8], when: &[u8]) -> Option<(u32, u32, u32)> {
    let bar = menubar_rect(ctx.main().0);
    let x = cluster_x(ctx, btext, when)?
        + battery_w(btext)
        + sound_w(ctx.readings.volume)
        + net_glyph_w()
        + gap();
    let y = bar.y + (bar.h - 10 * glyph_scale()) / 2;
    Some((x, y, search_glyph_w()))
}
