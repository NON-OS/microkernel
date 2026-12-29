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

//! The System theme: the terminal palette and the sixteen colours programs name,
//! worked out from the OS theme's roles. Each program colour takes a status ink
//! or a mix of inks, then steps towards the text until it clears 4.5:1 on the
//! ground and on both command block grounds over it, in every scheme. Black
//! and bright black are for rules and dim text, so they only have to show.

use nonos_toolkit::theme::contrast::{at_least, BODY, LARGE};
use nonos_toolkit::theme::derive::{mix, opaque, with_alpha};
use nonos_toolkit::theme::schemes::HIGH_CONTRAST;
use nonos_toolkit::theme::Roles;

use super::types::Theme;
use crate::paint::shade::text_grounds;

/// How far, of 255, black moves from the ground towards the text, and a
/// bright colour from its base towards the text; and one step towards the
/// text for a colour too faint.
const BLACK: u8 = 40;
const BRIGHT: u8 = 64;
const STEP: u8 = 16;

/// How see-through the ground starts, of 255, and how far it closes on each
/// step for a scheme whose text would not read.
const GLASS: u8 = 184;
const CLOSER: u8 = 8;
/// The darkest and the lightest that can show through.
const BEHIND: [u32; 2] = [0, u32::MAX];

pub fn theme(r: &Roles) -> Theme {
    let (bg, text) = (ground(r), r.text.argb());
    Theme {
        bg,
        fg: text,
        accent: legible(r.accent.argb(), bg, text),
        path: legible(r.accent_text.argb(), bg, text),
        dim: shown(r.muted.argb(), bg, text, LARGE),
        ok: legible(r.ok.argb(), bg, text),
        err: legible(r.danger.argb(), bg, text),
        run: r.quiet.argb(),
    }
}

/// The scheme's ground, see-through so the desktop shows behind the text, and
/// only as far as the text still reads with black or white behind it. High
/// contrast is opaque.
fn ground(r: &Roles) -> u32 {
    let (bg, text) = (r.bg.argb(), r.text.argb());
    if (bg, text) == (HIGH_CONTRAST.bg, HIGH_CONTRAST.text) {
        return bg;
    }
    let mut a = GLASS;
    while a < u8::MAX && !reads(text, with_alpha(bg, a), BODY) {
        a = a.saturating_add(CLOSER);
    }
    with_alpha(bg, a)
}

/// Red, green, yellow, blue, magenta, cyan, then their bright forms, with
/// black, white, bright black and bright white at the four ends.
pub fn ansi(r: &Roles) -> [u32; 16] {
    let (bg, text, accent, danger, ok) =
        (ground(r), r.text.argb(), r.accent.argb(), r.danger.argb(), r.ok.argb());
    let hues = [danger, ok, r.warn.argb(), accent, mix(danger, accent, 128), mix(accent, ok, 128)];
    let mut out = [text; 16];
    out[0] = mix(r.bg.argb(), text, BLACK);
    out[7] = legible(r.text_2.argb(), bg, text);
    out[8] = shown(r.muted.argb(), bg, text, LARGE);
    for (i, &hue) in hues.iter().enumerate() {
        out[1 + i] = legible(hue, bg, text);
        out[9 + i] = legible(mix(out[1 + i], text, BRIGHT), bg, text);
    }
    out
}

/// `c`, or the first step from it towards `text` that reads on `bg` and on
/// each command block's ground over it.
fn legible(c: u32, bg: u32, text: u32) -> u32 {
    shown(c, bg, text, BODY)
}

/// The same, to a floor of its own.
fn shown(c: u32, bg: u32, text: u32, floor: u32) -> u32 {
    let mut steps = (0..=u8::MAX).step_by(STEP as usize).map(|t| mix(c, text, t));
    steps.find(|&m| reads(m, bg, floor)).unwrap_or(text)
}

/// Whether `ink` clears `floor` on `bg` and both block grounds, whatever is
/// behind them.
fn reads(ink: u32, bg: u32, floor: u32) -> bool {
    text_grounds(bg).iter().all(|&g| {
        let alpha = (g >> 24) as u8;
        BEHIND.iter().all(|&b| at_least(ink, mix(opaque(b), opaque(g), alpha), floor))
    })
}
