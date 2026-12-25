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

use nonos_app_skeleton::{measure_ttf, PaintBuffer};
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::font::ttf::line_height;
use nonos_toolkit::paint::mixer::over;
use nonos_toolkit::theme::roles;
use nonos_toolkit::widgets::{Rect as TextBox, State as Lit, Surface};

use super::{badge, look::lead};
use crate::browser::omnibox::geometry::{pill_text, text_px};
use crate::browser::omnibox::notice::{network_notice, notice, room, NOTICE_GAP, NOTICE_PX};
use crate::browser::omnibox::LineEdit;
use crate::browser::paint::{field_text, marked_text, FieldInk};
use crate::browser::shell::host_shown::Doubt;
use crate::browser::shell::host_shown::{domain_span, rest_span};
use crate::browser::shell::route::Route;
use crate::browser::ui::rect::Rect;
use crate::browser::ui::toolbar_geom::ToolbarGeom;

const RADIUS: u32 = 12;
const RING: u32 = 2;
const ICON: u32 = 18;
const ICON_X: u32 = 11;
const HINT: &str = "Search or enter address";

/// What the address field shows: the text and where its caret and scroll
/// are, whether it has the keyboard, whether the page is https, why its
/// host is spelled out, whether the page was cut short, and the route.
pub struct Address<'a> {
    pub ed: &'a LineEdit,
    pub focused: bool,
    pub off: i32,
    pub secure: bool,
    pub doubt: Option<Doubt>,
    pub truncated: bool,
    pub route: Route,
    pub route_lit: Lit,
    /// How the network stands when it is not up, whole and short.
    pub network: Option<(&'static str, &'static str)>,
    /// Whether the page shown came over plain http.
    pub insecure: bool,
}

/// What an http page says at the start of the address.
pub const NOT_SECURE: &str = "Not secure";

fn ink() -> FieldInk {
    let r = roles();
    let select = over(r.surface.argb(), r.accent_wash.argb());
    FieldInk { text: r.text.argb(), hint: r.muted.argb(), select }
}

/// The rounded address field of toolbar `g`, drawn into the toolbar's own
/// buffer `fb`: a lock on an https page and a search glyph otherwise, the
/// text scrolled to keep the caret in its box, at its right end why the
/// host is spelled out or that the page was cut short (omnibox/notice.rs)
/// while the reader is not typing there, the route badge, and an accent
/// ring while it has the keyboard. Nothing of the page is drawn here: a
/// page's title is drawn in the tab strip, a surface of its own.
pub fn paint(fb: &mut PaintBuffer, g: &ToolbarGeom, a: &Address) {
    let p = g.pill;
    if p.w <= 0 || p.h <= 0 {
        return;
    }
    let (x, y, w, h) = (p.x as u32, p.y as u32, p.w as u32, p.h as u32);
    let (r, s) = (roles(), scale());
    let (radius, icon) = (s.px(RADIUS), s.px(ICON));
    fb.fill_rect(x, y, w, h, r.surface.argb());
    fb.fill_round(x, y, w, h, radius, r.raised.argb());
    if a.focused {
        fb.stroke_round(x, y, w, h, radius, s.px(RING), r.accent.argb());
    }
    let top = (p.y + (p.h - icon as i32) / 2).max(0) as u32;
    fb.icon(lead(a.secure), p.x as u32 + s.px(ICON_X), top, icon, r.muted.argb());
    let bar = Rect::new(0, 0, fb.width as i32, fb.height as i32);
    let full = pill_text(bar, false);
    let said = notice(a.doubt.filter(|_| !a.focused), a.truncated, full.w)
        .or_else(|| network_notice(a.network.filter(|_| !a.focused), full.w));
    let t = TextBox { w: full.w.saturating_sub(said.map_or(0, |(_, room)| room)), ..full };
    /* At rest, an http page says so before its address, and the address
     * sets apart the domain the page belongs to; while typing, the text is
     * the reader's alone. */
    let lead_room = match a.insecure && !a.focused {
        true => lead_words(fb, t, NOT_SECURE),
        false => 0,
    };
    let t = TextBox { x: t.x + lead_room, w: t.w.saturating_sub(lead_room), ..t };
    match domain_span(&a.ed.text).filter(|_| !a.focused) {
        Some(mark) => at_rest(fb, t, &a.ed.text, mark),
        None => field_text(fb, (t.x, t.y, t.w, t.h), a.ed, (a.focused, a.off), HINT, ink()),
    }
    if let Some((words, room)) = said {
        say(fb, t, words, room);
    }
    badge::paint(fb, g.route, a.route, a.route_lit);
}

/* The address no one is typing in, its domain set apart, as much of it as
 * the box holds whole: the scheme goes first, then the path, never the
 * host (host_shown.rs rest_span). */
fn at_rest(fb: &mut PaintBuffer, t: TextBox, text: &str, (a, b): (usize, usize)) {
    let fits = |s: &str| measure_ttf(s, text_px()).max(0) as u32 <= t.w;
    let (s, e) = rest_span(text, fits);
    let mark = (a.clamp(s, e) - s, b.clamp(s, e) - s);
    marked_text(fb, (t.x, t.y, t.w, t.h), &text[s..e], 0, mark, ink());
}

/* The notice in the room the text leaves at its right end. */
fn say(fb: &mut PaintBuffer, t: TextBox, words: &str, room: u32) {
    let (gap, px) = (scale().px(NOTICE_GAP), scale().font(NOTICE_PX));
    let mut sub = fb.sub(t.x + t.w + gap, t.y, room.saturating_sub(gap), t.h);
    let ty = (t.h as i32 - line_height(px)) / 2;
    sub.text_ttf(0, ty, words, roles().warn.argb(), px);
}

/* `words` at the start of the text box, as the notice is drawn; the room
 * they take, gap included. */
fn lead_words(fb: &mut PaintBuffer, t: TextBox, words: &str) -> u32 {
    let (gap, px) = (scale().px(NOTICE_GAP), scale().font(NOTICE_PX));
    let room = room(words).min(t.w / 2);
    let mut sub = fb.sub(t.x, t.y, room.saturating_sub(gap), t.h);
    let ty = (t.h as i32 - line_height(px)) / 2;
    sub.text_ttf(0, ty, words, roles().warn.argb(), px);
    room
}
