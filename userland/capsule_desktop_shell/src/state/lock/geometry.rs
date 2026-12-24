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

//! Where the lock screen puts its clock, date, field and note on one
//! output, in drawing pixels: the display scale in quarters of a pixel,
//! each logical size taken through it as the rest of the chrome takes its
//! sizes (render/ui_font `px`), and what the chosen Text size adds to each
//! line (`Grow`). With nothing
//! added the layout is the one the usual size has always had; a taller
//! line moves what is above the field up and makes the field taller by
//! exactly its growth. The field shows a dot of a fixed size for each
//! character typed, whatever the text size, so what it holds never changes.

#[path = "geometry_prompt.rs"]
mod prompt;
pub use prompt::prompt;

pub type Rect4 = (u32, u32, u32, u32);

/// Drawing pixels the chosen Text size adds to a line of the clock, of the
/// date (and a prompt title, the same size) and of body text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Grow {
    pub time: u32,
    pub date: u32,
    pub ui: u32,
}

/// The display scale, the chosen Text size and the lines' growth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unit {
    /// Drawing pixels per logical pixel, in quarters: 4 is one to one.
    pub q: u32,
    /// The chosen Text size, of `TEXT_ONE`: the prompt's widths grow by it,
    /// so a line that fits it at the usual size fits it at every size.
    pub text: u32,
    pub grow: Grow,
}

/// The Text size at which the prompt is as wide as it is drawn at the
/// usual size (nonos_toolkit font::ttf::text_scale::ONE).
pub const TEXT_ONE: u32 = 1024;

impl Unit {
    /// `v` logical pixels, to the nearest drawing pixel.
    pub fn px(&self, v: u32) -> u32 {
        (v * self.q.max(4) + 2) / 4
    }

    /// `v` logical pixels of a width that holds text, grown by the Text size.
    pub fn wide(&self, v: u32) -> u32 {
        (u64::from(self.px(v)) * u64::from(self.text.max(TEXT_ONE)) / u64::from(TEXT_ONE)) as u32
    }
}

/// `u` whole drawing pixels per logical pixel at the usual text size.
impl From<u32> for Unit {
    fn from(u: u32) -> Unit {
        Unit { q: 4 * u.max(1), text: TEXT_ONE, grow: Grow::default() }
    }
}

const FIELD_W: u32 = 420;
const FIELD_H: u32 = 44;
const SIDE: u32 = 24;
const TIME_ABOVE: u32 = 190;
const DATE_ABOVE: u32 = 72;
const NOTE_BELOW: u32 = 18;
/// From the lines to the edge of the card they are on.
const CARD_SIDE: u32 = 48;
pub const CARD_ABOVE: u32 = 24;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Places {
    pub time_y: u32,
    pub date_y: u32,
    pub field: Rect4,
    pub note_y: u32,
}

pub fn places(out: Rect4, at: impl Into<Unit>) -> Places {
    let (ox, oy, ow, oh) = out;
    let at = at.into();
    let (g, s) = (at.grow, |v: u32| at.px(v));
    let w = s(FIELD_W).min(ow.saturating_sub(2 * s(SIDE))).max(s(1).min(ow));
    let h = (s(FIELD_H) + g.ui).min(oh);
    let x = ox + (ow - w) / 2;
    let y = oy + oh.saturating_sub(h) / 2;
    Places {
        time_y: y.saturating_sub(s(TIME_ABOVE) + g.date + g.time).max(oy),
        date_y: y.saturating_sub(s(DATE_ABOVE) + g.date).max(oy),
        field: (x, y, w, h),
        note_y: (y + h + s(NOTE_BELOW)).min(oy + oh),
    }
}

/// The card the time, the date, the field and the note are on while the
/// wallpaper shows round it: from above the time to below a note `note_h`
/// tall, clipped to the output. It grows with the Text size, for the lines
/// grow past the field, and is the same whatever they say.
pub fn card(out: Rect4, at: impl Into<Unit>, note_h: u32) -> Rect4 {
    let at = at.into();
    let (p, above) = (places(out, at), at.px(CARD_ABOVE));
    let w = at.wide(FIELD_W).max(p.field.2).saturating_add(2 * at.px(CARD_SIDE)).min(out.2);
    let y = p.time_y.saturating_sub(above).max(out.1);
    let end = p.note_y.saturating_add(note_h + above).min(out.1.saturating_add(out.3));
    (out.0 + (out.2 - w) / 2, y, w, end.saturating_sub(y))
}

/// The rows a tick of the locked clock changes on output `out`: from the
/// time top through the date and the field to `note_h` pixels below the
/// note top (its count down), clipped to the output.
pub fn tick_band(out: Rect4, at: impl Into<Unit>, note_h: u32) -> Rect4 {
    let p = places(out, at);
    let end = out.1.saturating_add(out.3);
    let bottom = p.note_y.saturating_add(note_h).min(end);
    (out.0, p.time_y, out.2, bottom.saturating_sub(p.time_y))
}

/// One box over the tick band of every output: what a clock tick shows while
/// locked. With no output known the curtain is drawn over `whole`, and so is
/// the band.
pub fn tick_bounds(outputs: &[Rect4], whole: Rect4, at: impl Into<Unit>, note_h: u32) -> Rect4 {
    let at = at.into();
    let outs = if outputs.is_empty() { core::slice::from_ref(&whole) } else { outputs };
    let mut b: Option<(u32, u32, u32, u32)> = None;
    for &o in outs {
        let (x, y, w, h) = tick_band(o, at, note_h);
        let (r, s) = (x.saturating_add(w), y.saturating_add(h));
        b = Some(match b {
            None => (x, y, r, s),
            Some((x0, y0, r0, s0)) => (x0.min(x), y0.min(y), r0.max(r), s0.max(s)),
        });
    }
    let (x0, y0, r, s) = b.unwrap_or((whole.0, whole.1, whole.0, whole.1));
    (x0, y0, r - x0, s - y0)
}

/// The field on every output: where the pointer is drawn while locked.
pub fn fields(outputs: &[Rect4], at: impl Into<Unit>) -> alloc::vec::Vec<Rect4> {
    let at = at.into();
    outputs.iter().map(|&o| places(o, at).field).collect()
}

/// Whether (x, y) is inside `r`.
pub fn inside(r: Rect4, x: u32, y: u32) -> bool {
    x >= r.0 && y >= r.1 && x - r.0 < r.2 && y - r.1 < r.3
}
