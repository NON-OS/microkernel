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
//! The look of the display: glass panels over the night in the NØNOS design
//! the colours of system, spacing and corners (nonos_toolkit::design), so the
//! City looks like the rest of the system. The panels are the brand Ink
//! surface seen through; the accent is NØNOS Cyan.

use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::roles::{Roles, HIGH_CONTRAST, INK as R};
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::design::size::{CARD_RADIUS, PILL_H};
use nonos_toolkit::design::spacing::SPACE;
use nonos_toolkit::design::text_role::TextRole;
use nonos_toolkit::font::ttf::text_scale::{scale as text_scale, ONE as TEXT_ONE};
use nonos_toolkit::font::ttf::MIN_UI_PX;
use nonos_toolkit::text::watch;
use nonos_toolkit::theme::{snapshot, theme_of, Theme};

/// `c` seen through, at `alpha` of 255.
pub const fn through(c: u32, alpha: u32) -> u32 {
    (alpha << 24) | (c & 0x00FF_FFFF)
}

/// The roles the HUD is drawn in: the brand's dark Ink, or the high-contrast
/// roles while the person has high contrast on. The City drew in Ink
/// whatever was set, so with high contrast on its labels stayed grey on
/// glass the street showed through, where every other window turned white on
/// black.
pub fn hud_roles() -> Roles {
    match high_contrast() {
        true => HIGH_CONTRAST,
        false => R,
    }
}

/// Whether the theme taken is high contrast: it replaces every scheme with
/// the one, so it is that theme whatever was picked before, its colours
/// compared and not the count of themes the store has taken.
pub fn high_contrast() -> bool {
    Theme { revision: 0, ..snapshot() } == theme_of(0, true)
}

/// Opaque enough that every colour the display writes on it holds 4.5:1
/// even over a white pixel (city_proofs tests/hud/contrast.rs); the ember is
/// the colour that sets the floor. In high contrast the panels are solid, so
/// nothing of the street shows behind a word.
pub fn glass_fill() -> u32 {
    through(hud_roles().surface, if high_contrast() { 0xFF } else { 0xDC })
}
/// What an overlay stands on (display.rs): the ground, dimming the City and
/// its panels behind; in high contrast it hides them.
pub fn scrim() -> u32 {
    through(hud_roles().ground, if high_contrast() { 0xFF } else { 0xC0 })
}
pub fn edge() -> u32 {
    hud_roles().rule
}
pub fn ink() -> u32 {
    hud_roles().text
}
pub fn muted() -> u32 {
    hud_roles().text2
}
pub fn accent() -> u32 {
    hud_roles().accent
}
pub fn warm() -> u32 {
    hud_roles().warn
}
pub fn ember() -> u32 {
    hud_roles().bad
}
pub fn ok_ink() -> u32 {
    hud_roles().ok
}
/// What waits on the user: the warning role, as the amber of the city is.
pub fn gold() -> u32 {
    hud_roles().warn
}
/// The banner over the city while a recording plays, under dark type.
pub fn banner_fill() -> u32 {
    through(warm(), 0xE0)
}
/// A picked row fill, and the empty track of the slider.
pub fn select() -> u32 {
    hud_roles().select
}
pub fn track() -> u32 {
    hud_roles().rule
}
/// Dark type on a filled chip or banner.
pub fn on_fill() -> u32 {
    hud_roles().on_accent
}
/// The districts of the map, alternating between the raised and the plain surface.
pub fn districts() -> [u32; 2] {
    [hud_roles().raised, hud_roles().surface]
}

/// `logical` pixels at the scale of the display, grown by the chosen text size.
/// The skeleton sets the scale from the size of the display (2x at 3840x2160),
/// so the HUD keeps its size to the eye; its type grows with the text size
/// (nonos_toolkit::ttf::text_scale), so every row, pill and panel the type sits
/// in grows with it, and a label stays inside its box at the largest size.
pub fn px(logical: u32) -> u32 {
    let grown = u64::from(logical) * u64::from(text_scale()) / u64::from(TEXT_ONE);
    scale().px(u32::try_from(grown).unwrap_or(u32::MAX))
}

/// A signed offset at the scale of the display.
pub fn off(logical: i32) -> i32 {
    let p = px(logical.unsigned_abs()) as i32;
    if logical < 0 {
        -p
    } else {
        p
    }
}

/// Type from the design system, at the scale of the display: small text at its
/// readable floor, body and titles at their text roles.
pub fn small() -> f32 {
    scale().font(MIN_UI_PX)
}
pub fn body() -> f32 {
    scale().font(TextRole::Body.px())
}
pub fn title() -> f32 {
    scale().font(TextRole::Title.px())
}

/// Space between the screen edge and a panel, and inside a panel.
pub fn margin() -> u32 {
    px(SPACE[3] as u32)
}
pub fn pad() -> u32 {
    px(SPACE[3] as u32)
}
pub fn pill_h() -> u32 {
    px(PILL_H)
}

/// Whether a panel names itself to the watch: not in the Work view, whose
/// cards are drawn on surfaces of their own after its one glass panel
/// (work/frame.rs), and are held to their room by its own proofs.
static SCOPED: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(true);

pub fn scoped(on: bool) {
    SCOPED.store(on, core::sync::atomic::Ordering::Relaxed);
}

/// The box at (x, y), `w` by `h`, holds the type drawn after it, for a proof
/// watching the text (toolkit text/watch.rs); nothing in a built City.
pub fn holds(x: u32, y: u32, w: u32, h: u32) {
    if SCOPED.load(core::sync::atomic::Ordering::Relaxed) {
        let (x0, y0) = (i64::from(x), i64::from(y));
        watch::panel(Some([x0, y0, x0 + i64::from(w), y0 + i64::from(h)]));
    }
}

pub fn glass(fb: &mut PaintBuffer, x: u32, y: u32, w: u32, h: u32) {
    // The panel the type after it is drawn in, for a proof watching the
    // text (toolkit text/watch.rs); nothing in a built City.
    holds(x, y, w, h);
    fb.fill_round(x, y, w, h, px(CARD_RADIUS), glass_fill());
    fb.stroke_round(x, y, w, h, px(CARD_RADIUS), scale().hair(), edge());
}

/// A rounded chip with `label`, filled when `on`; its width.
pub fn chip(fb: &mut PaintBuffer, x: u32, y: u32, label: &str, on: bool) -> u32 {
    let w = fb.measure_ttf(label, small()).max(0) as u32 + px(20);
    if on {
        chip_filled(fb, x, y, label, accent());
    } else {
        let h = pill_h();
        let around = watch::panel_now();
        holds(x, y, w, h);
        fb.stroke_round(x, y, w, h, h / 2, scale().hair(), hud_roles().edge);
        fb.text_ttf(x as i32 + off(10), y as i32 + off(6), label, muted(), small());
        watch::panel(around);
    }
    w
}

/// A dot of colour `c` before a figure, as the city draws that thing.
pub fn dot(fb: &mut PaintBuffer, x: u32, y: u32, c: u32) {
    fb.fill_round(x, y, px(8), px(8), px(4), c);
}

/// A filled chip in colour `c`, its label dark on it; its width.
pub fn chip_filled(fb: &mut PaintBuffer, x: u32, y: u32, label: &str, c: u32) -> u32 {
    let w = fb.measure_ttf(label, small()).max(0) as u32 + px(20);
    let h = pill_h();
    let around = watch::panel_now();
    holds(x, y, w, h);
    fb.fill_round(x, y, w, h, h / 2, c);
    fb.text_ttf(x as i32 + off(10), y as i32 + off(6), label, hud_roles().on_accent, small());
    watch::panel(around);
    w
}
