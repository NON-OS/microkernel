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

//! The few shapes of the design: square buttons, framed boxes, one-pixel
//! rules. Nothing is rounded.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::widgets::Rect;

use super::ink::{AMBER, BORDER, CYAN, GROUND, OFF, TEXT, UNIT};
use super::kind::Kind;
use super::pen::{line, px, text, width};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    /// Cyan with black words: the one thing the screen is for.
    Primary,
    Plain,
    /// Amber with black words: once done it cannot be undone.
    Final,
    /// Drawn, but it takes no press now.
    Off,
}

pub fn fill(fb: &mut PaintBuffer, r: Rect, ink: u32) {
    if let Some(r) = super::scroll::moved(r) {
        fb.fill_rect(r.x, r.y, r.w, r.h, ink);
    }
}

/// A one-pixel (at this scale, a hairline) rule under `y`.
pub fn rule(fb: &mut PaintBuffer, x: u32, y: u32, w: u32, ink: u32) {
    fill(fb, Rect::new(x, y, w, scale().hair()), ink);
}

/// A frame `t` logical pixels thick around `r`.
pub fn frame(fb: &mut PaintBuffer, r: Rect, t: u32, ink: u32) {
    let t = px(t).max(scale().hair());
    fill(fb, Rect::new(r.x, r.y, r.w, t), ink);
    fill(fb, Rect::new(r.x, r.y + r.h.saturating_sub(t), r.w, t), ink);
    fill(fb, Rect::new(r.x, r.y, t, r.h), ink);
    fill(fb, Rect::new(r.x + r.w.saturating_sub(t), r.y, t, r.h), ink);
}

/// How wide a button with `label` is.
pub fn button_w(label: &str) -> u32 {
    width(Kind::Button, label) + 2 * px(30)
}

/// The height of a button: 52 at the usual Text size, more with larger text.
pub fn button_h() -> u32 {
    px(52).max(line(Kind::Button) + px(20))
}

/// A button at `x`, `y`; its rectangle, for the press table.
pub fn button(fb: &mut PaintBuffer, x: u32, y: u32, label: &str, style: Style) -> Rect {
    let r = Rect::new(x, y, button_w(label), button_h());
    let words = match style {
        Style::Primary => {
            fill(fb, r, CYAN);
            GROUND
        }
        Style::Final => {
            fill(fb, r, AMBER);
            GROUND
        }
        Style::Plain => {
            frame(fb, r, 1, BORDER);
            TEXT
        }
        Style::Off => {
            frame(fb, r, 1, OFF);
            UNIT
        }
    };
    let top = y + (r.h.saturating_sub(line(Kind::Button))) / 2;
    text(fb, x + px(30), top, Kind::Button, label, words);
    r
}

/// A button that is held, of its `style`: the ink whole when it may be held,
/// dimmed and filling from the left as the hold goes on (`share`
/// thousandths), grey when off.
pub fn hold_button(
    fb: &mut PaintBuffer,
    x: u32,
    y: u32,
    label: &str,
    share: Option<u32>,
    style: Style,
) -> Rect {
    let r = Rect::new(x, y, button_w(label), button_h());
    let (ink, dim) = match style {
        Style::Primary => (CYAN, DIM_CYAN),
        Style::Final => (AMBER, DIM_AMBER),
        Style::Plain | Style::Off => return button(fb, x, y, label, style),
    };
    match share {
        Some(k) => {
            fill(fb, r, dim);
            fill(fb, Rect::new(x, y, r.w * k.min(1000) / 1000, r.h), ink);
        }
        None => fill(fb, r, ink),
    }
    let top = y + (r.h.saturating_sub(line(Kind::Button))) / 2;
    text(fb, x + px(30), top, Kind::Button, label, GROUND);
    r
}

/// How far a hold of the button `r` is, over its foot, in thousandths: a
/// dark track with the part done in white, seen on a button of any ink.
pub fn hold_bar(fb: &mut PaintBuffer, r: Rect, share: u32) {
    let h = px(6).min(r.h);
    let y = r.y + r.h - h;
    fb.fill_rect(r.x, y, r.w, h, GROUND);
    fb.fill_rect(r.x, y, r.w * share.min(1000) / 1000, h.saturating_sub(px(1)), TEXT);
}

/// The ground of a held button, by its ink.
const DIM_CYAN: u32 = 0xFF2A_6B6B;
const DIM_AMBER: u32 = 0xFF7A_5A2A;
