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

//! The City art directions as design-system themes: how the drawn city is
//! graded (its colour), how long a lit cell persists (its motion), and the
//! scanline over it. The City draws every pixel from a live record; a theme
//! changes how that record looks, never what is drawn. The HUD keeps the
//! design the roles of system over every theme.

/// One art direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CityTheme {
    /// The name the City says it by, and the showcase selects it by.
    pub key: &'static str,
    /// The name shown to a person.
    pub name: &'static str,
    /// Graded to one hue: every colour becomes this ink at its own
    /// brightness, but for the alarm hues (`keep_alarm`). None draws the
    /// the colours of city.
    pub mono: Option<u32>,
    /// Refusals and warnings (red and amber) keep their colour.
    pub keep_alarm: bool,
    /// How much the brightness of a graded pixel is raised, of 256 (256 keeps
    /// it), before the ink: the night floor lifted so structure reads.
    pub lift: u32,
    /// How much of the last frame a cell keeps, of 256: phosphor persistence,
    /// so what moves leaves a fading trail. 0 is none.
    pub persist: u32,
    /// How much every other row is darkened, of 256. 0 is none.
    pub scanline: u32,
}

/// Glacier: cold white light on black, an ice-blue city where only a
/// refusal or a warning carries colour, a faint trail and no scanline.
pub const GLACIER: CityTheme = CityTheme {
    key: "glacier",
    name: "Glacier",
    mono: Some(0x00C8_ECFF),
    keep_alarm: true,
    lift: 384,
    persist: 56,
    scanline: 0,
};

impl CityTheme {
    /// `px` (0xRRGGBB) in this theme: toned to its ink, or kept as drawn
    /// when the theme keeps the colours of the scene.
    pub fn ink(&self, px: u32) -> u32 {
        match self.mono {
            Some(ink) => tone(px, ink, self.keep_alarm, self.lift),
            None => px & 0x00FF_FFFF,
        }
    }
}

/// A pixel graded to `ink` at its own brightness raised by `lift` (of 256),
/// unless it is an alarm hue (red or amber: refusals and warnings) and
/// `keep_alarm` holds.
pub fn tone(px: u32, ink: u32, keep_alarm: bool, lift: u32) -> u32 {
    let (r, g, b) = ((px >> 16) & 0xFF, (px >> 8) & 0xFF, px & 0xFF);
    if keep_alarm && r > b + 64 && r > g + 40 {
        return px & 0x00FF_FFFF;
    }
    let y = (((r * 54 + g * 183 + b * 19) >> 8) * lift / 256).min(255);
    let ch = |s: u32| ((((ink >> s) & 0xFF) * y / 255) & 0xFF) << s;
    ch(16) | ch(8) | ch(0)
}

/// Neon noir: the neon of the city over a deep night, cyan for health,
/// magenta for agents at work, a short persistence on what moves.
pub const NEON_NOIR: CityTheme = CityTheme {
    key: "neon-noir",
    name: "Neon noir",
    mono: None,
    keep_alarm: true,
    lift: 256,
    persist: 96,
    scanline: 0,
};

/// Phosphor: a green-phosphor console come alive, every record in one green
/// at its own brightness, refusals and warnings in their own red and amber,
/// a long phosphor trail and a fine scanline.
pub const PHOSPHOR: CityTheme = CityTheme {
    key: "phosphor",
    name: "Phosphor",
    mono: Some(0x0039_FF7A),
    keep_alarm: true,
    lift: 640,
    persist: 176,
    scanline: 48,
};

/// The directions in the order the City steps through them, the first
/// the one it opens in.
pub const CITY_THEMES: [CityTheme; 3] = [GLACIER, NEON_NOIR, PHOSPHOR];
