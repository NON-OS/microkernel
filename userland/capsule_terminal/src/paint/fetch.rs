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

//! The fresh-terminal splash: the NONOS banner over the system's facts, the 3D
//! emblem beside them. All text is anti-aliased TrueType.

use nonos_app_skeleton::PaintBuffer;
use nonos_libc::mk_uptime_ms;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::theme::derive::with_alpha;

use super::fetch_banner::draw_banner;
use super::fetch_uptime::uptime_str;
use super::user_host::draw_fetch_id;
use crate::layout::Rect;
use crate::term::theme::types::Theme;

#[path = "fetch_emblem.rs"]
pub mod fetch_emblem;
#[path = "fetch_palette.rs"]
mod fetch_palette;
#[path = "fetch_row.rs"]
mod fetch_row;
use core::cell::{Cell, RefCell};
use fetch_emblem::{beside, Art};
use fetch_palette::draw_palette;
use fetch_row::{lp, row, BANNER_PAD, INFO_PX, ROW, RULE_W};

/// Where the emblem stands right of the facts' left edge, and below the banner.
const EMBLEM_X: u32 = 470;
const EMBLEM_Y: u32 = 22;

/// `kept`: the emblem as last drawn, and where the uptime row is drawn, which
/// is noted for a frame that changes that row alone. `swatches` are the program
/// colours in force, shown the way neofetch does.
pub fn draw_fetch(
    fb: &mut PaintBuffer,
    at: (u32, u32, u32),
    t: &Theme,
    kept: (&RefCell<Art>, &Cell<Option<Rect>>),
    swatches: &[u32],
) {
    let (art, uptime_at) = kept;
    let (x, body_y, right) = at;
    let (ix, edge) = (x as i32, right as i32);
    let (s, row_h) = (scale(), lp(ROW));
    let after = draw_banner(fb, ix, body_y as i32 + lp(BANNER_PAD), edge, t);
    let _ = fb.text_ttf(ix, after + lp(4), "ZeroState Cryptographic OS", t.dim, s.font(14.0));

    let mut y = after + lp(34);
    draw_fetch_id(fb, ix, y, s.font(INFO_PX), t);
    let rule = (edge - ix).clamp(0, lp(RULE_W)) as u32;
    fb.fill_rect(ix as u32, (y + lp(16)) as u32, rule, s.hair(), t.dim);
    y += lp(32);

    row(fb, ix, y, "os", super::fetch_boot::os_line(), t);
    y += row_h;
    let mut kb = [0u8; 48];
    let kn = super::fetch_version::kernel_line(&mut kb);
    row(fb, ix, y, "kernel", core::str::from_utf8(&kb[..kn]).unwrap_or(""), t);
    y += row_h;
    row(fb, ix, y, "shell", "nox", t);
    y += row_h;
    // The kernel's record of who signed this terminal, not a fixed claim.
    let signed = crate::command::builtin::receipt::own_line();
    row(fb, ix, y, "signed", core::str::from_utf8(signed).unwrap_or(""), t);
    y += row_h;
    row(fb, ix, y, "arch", super::fetch_arch::arch(), t);
    y += row_h;

    // The system's uptime, as `uptime` reports it; it was the tab's age.
    let mut buf = [0u8; 24];
    let n = uptime_str(mk_uptime_ms().max(0) as u64, &mut buf);
    row(fb, ix, y, "uptime", core::str::from_utf8(&buf[..n]).unwrap_or(""), t);
    uptime_at.set(crate::term::terminal::uptime_row::row_rect(ix, y, edge, row_h as u32));
    // Where to begin: the four keys a first session needs, named on screen.
    row(fb, ix, y + row_h, "start", crate::command::builtin::help_pages::START, t);
    y += 2 * row_h + lp(6);

    draw_palette(fb, ix as u32, y as u32, swatches);
    let spot = (x + s.px(EMBLEM_X), after as u32 + s.px(EMBLEM_Y), right);
    beside(fb, spot, with_alpha(t.bg, 0), art);
}
