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

//! The right-hand status cluster: battery (a gauge for a reading, plain
//! words for no battery or an unreadable one, in the warning colour when
//! low), the speaker (the volume, or that nothing can play), network and the date-time stamp, all from live readings, set
//! straight on the bar with no tile behind them. The machine's heat, when a
//! zone is past a mark, sits just left of it (`heat`), the tray's labels left
//! of that.

use super::battery_glyph::battery_glyph;
use super::cluster::cluster_x;
use super::glyph_w::{batt_glyph_w, net_glyph_w, search_slot_w};
use super::metrics::gap;
use super::net_glyph::net_glyph;
use super::search_box::{fitted, has_gauge, sound_w};
use super::sound_glyph::sound_glyph;
use crate::render::layout::menubar_rect;
use crate::render::text_aa::text_aa_bytes;
use crate::render::ui_font::{glyph_scale, px, top_y_centered, STATUS_PX};
use crate::state::indicators::clock_stamp::{stamp, STAMP_LEN};
use crate::state::indicators::{battery, battery_text};
use crate::state::Context;

pub(super) fn status(ctx: &Context) {
    let bar = menubar_rect(ctx.main().0);
    // Read once a second by the tick (refresh_clock), not here: the chrome is
    // painted on every menu hover and press, and each paint asked the DHCP
    // client, on the shell's only thread, which waits while it gets an address.
    let online = ctx.readings.net_was_online;
    let (batt, ac, left) = battery::reading();
    let pct = batt.percent();
    let mut bbuf = [0u8; battery_text::LABEL_MAX];
    let blen = battery_text::bar_label(batt, ac, left, &mut bbuf);
    let mut sbuf = [b'-'; STAMP_LEN];
    let when: &[u8] = match stamp(&mut sbuf, ctx.readings.clock_24h, ctx.readings.tz_hours) {
        Some(n) => &sbuf[..n],
        None => b"--:--",
    };
    let btext = fitted(ctx, &bbuf[..blen], when);
    let Some(mut x) = cluster_x(ctx, btext, when) else {
        return;
    };
    let room = super::heat::heat(ctx, x);
    let room = super::airplane::airplane(ctx, room);
    super::tray::tray(ctx, room);
    let glyph_y = bar.y + (bar.h - 12 * glyph_scale()) / 2;
    let text_y = top_y_centered(bar.y, bar.h, STATUS_PX);
    if !btext.is_empty() {
        if has_gauge(btext) {
            battery_glyph(ctx, x, glyph_y, pct);
            x += batt_glyph_w() + px(6);
        }
        // Low with no charger in: the words in the warning colour, since the
        // gauge's fill is a pixel or two wide by then and says nothing.
        let ink = if battery_text::battery_low(batt, ac) {
            ctx.palette.warn
        } else {
            ctx.palette.text_dim
        };
        x = text_aa_bytes(ctx, x, text_y, btext, ink, STATUS_PX) + gap();
    }
    if let Some(speaker) = ctx.readings.sound {
        sound_glyph(ctx, x, glyph_y, speaker);
        x += sound_w(Some(speaker));
    }
    net_glyph(ctx, x, glyph_y, online, ctx.readings.net_no_internet);
    x += net_glyph_w() + gap();
    super::magnifier::magnifier(ctx, btext, when);
    x += search_slot_w();
    text_aa_bytes(ctx, x, text_y, when, ctx.palette.text, STATUS_PX);
}
