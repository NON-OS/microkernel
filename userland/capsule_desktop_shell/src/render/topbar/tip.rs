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

//! The tooltip over the bar's battery, speaker or network icon while the
//! pointer is on it (`Context::bar_tip`): the words a screen reader gives
//! that icon (state/indicators/battery_text/tip.rs), the speaker's the
//! volume notice's ("Volume 45%", "Muted", state/volume/notice.rs), below the icon where the status
//! cluster drew it (status.rs), by the shared tooltip (render/tip_view.rs).
//! Not while a menu, the Launchpad or an icon drag has the pointer.

use super::cluster::cluster_x;
use super::glyph_w::net_glyph_w;
use super::glyph_w::sound_glyph_w;
use super::metrics::gap;
use super::search_box::{battery_w, fitted, sound_w};
use crate::render::layout::{menubar_rect, Rect};
use crate::render::menu_view::bounds;
use crate::render::surface::surface;
use crate::render::tip_view;
use crate::state::indicators::battery;
use crate::state::indicators::battery_text::{self, tip, BarIcon, SPOKEN_MAX};
use crate::state::indicators::clock_stamp::{stamp, STAMP_LEN};
use crate::state::volume::{notice, Heard};
use crate::state::Context;

/// Where the battery (glyph and label, when the bar has room for them), the
/// speaker (while sound plays) and the network glyph were drawn, the bar's
/// height each.
struct Anchors {
    batt: Option<Rect>,
    sound: Option<Rect>,
    net: Rect,
}

fn anchors(ctx: &Context) -> Option<Anchors> {
    let mut bbuf = [0u8; battery_text::LABEL_MAX];
    let (batt, ac, left) = battery::reading();
    let blen = battery_text::bar_label(batt, ac, left, &mut bbuf);
    let mut sbuf = [b'-'; STAMP_LEN];
    let when: &[u8] = match stamp(&mut sbuf, ctx.readings.clock_24h, ctx.readings.tz_hours) {
        Some(n) => &sbuf[..n],
        None => b"--:--",
    };
    let btext = fitted(ctx, &bbuf[..blen], when);
    let bar = menubar_rect(ctx.main().0);
    let x = cluster_x(ctx, btext, when)?;
    let bw = battery_w(btext);
    let batt = (bw > 0).then(|| Rect { x, y: bar.y, w: bw - gap(), h: bar.h });
    let sw = sound_w(ctx.readings.volume);
    let sound = (sw > 0).then(|| Rect { x: x + bw, y: bar.y, w: sound_glyph_w(), h: bar.h });
    let net = Rect { x: x + bw + sw, y: bar.y, w: net_glyph_w(), h: bar.h };
    Some(Anchors { batt, sound, net })
}

fn anchor(ctx: &Context, icon: BarIcon) -> Option<Rect> {
    let at = anchors(ctx)?;
    match icon {
        BarIcon::Battery => at.batt,
        BarIcon::Sound => at.sound,
        BarIcon::Net => Some(at.net),
    }
}

/// The bar icon at `(x, y)`, if it has a tooltip.
pub fn icon_at(ctx: &Context, x: i32, y: i32) -> Option<BarIcon> {
    let (x, y) = (u32::try_from(x).ok()?, u32::try_from(y).ok()?);
    let inside = |r: Rect| x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h;
    let at = anchors(ctx)?;
    if at.batt.is_some_and(inside) {
        Some(BarIcon::Battery)
    } else if at.sound.is_some_and(inside) {
        Some(BarIcon::Sound)
    } else {
        inside(at.net).then_some(BarIcon::Net)
    }
}

fn pointer_free(ctx: &Context) -> bool {
    #[cfg(feature = "desktop-dock")]
    if ctx.launchpad_ui.launchpad {
        return false;
    }
    ctx.menubar.open.is_none()
        && ctx.desk_ui.desktop_menu.is_none()
        && ctx.desk_ui.drag_from.is_none()
}

/// The icon whose tooltip shows, where it was drawn, and the tooltip's words.
fn shown(ctx: &Context, buf: &mut [u8; SPOKEN_MAX]) -> Option<(Rect, usize)> {
    let icon = ctx.bar_tip.filter(|_| pointer_free(ctx))?;
    let at = anchor(ctx, icon)?;
    if icon == BarIcon::Sound {
        let volume = ctx.readings.volume?;
        return Some((at, notice(Heard::Playing(volume), buf)));
    }
    let net = (ctx.readings.net_was_online, ctx.readings.net_no_internet);
    Some((at, tip(icon, net, battery::reading(), buf)))
}

fn text(buf: &[u8]) -> &str {
    core::str::from_utf8(buf).unwrap_or("")
}

/// Where the tooltip shows, if one does.
pub fn tip_rect(ctx: &Context) -> Option<Rect> {
    let mut buf = [0u8; SPOKEN_MAX];
    let (at, n) = shown(ctx, &mut buf)?;
    Some(tip_view::place(text(&buf[..n]), at, bounds(ctx.main().0, ctx.main().1)))
}

/// Draws the tooltip, if one shows.
pub fn paint_tip(ctx: &Context) {
    let mut buf = [0u8; SPOKEN_MAX];
    if let Some((at, n)) = shown(ctx, &mut buf) {
        tip_view::draw(&mut surface(ctx), text(&buf[..n]), at, bounds(ctx.main().0, ctx.main().1));
    }
}
