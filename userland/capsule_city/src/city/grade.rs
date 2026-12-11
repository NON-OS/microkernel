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
//! The chosen art direction applied to the city just drawn, before the HUD
//! goes over it (nonos_toolkit::design::city_theme): its colour, a phosphor
//! persistence that leaves a fading trail behind what moves, and a scanline.
//! It changes how each record looks, never what is drawn.

use alloc::vec::Vec;

use nonos_toolkit::design::city_theme::CityTheme;

/// A pixel graded to `ink` at its own brightness, unless it is an alarm hue
/// (red or amber: refusals and warnings) and the theme keeps those.
pub fn tone(px: u32, ink: u32, keep_alarm: bool, lift: u32) -> u32 {
    let (r, g, b) = ((px >> 16) & 0xFF, (px >> 8) & 0xFF, px & 0xFF);
    if keep_alarm && r > b + 64 && r > g + 40 {
        return px & 0x00FF_FFFF;
    }
    let y = (((r * 54 + g * 183 + b * 19) >> 8) * lift / 256).min(255);
    let ch = |s: u32| ((((ink >> s) & 0xFF) * y / 255) & 0xFF) << s;
    ch(16) | ch(8) | ch(0)
}

/// `now` with `last` kept at `persist` of 256, channel by channel: the brighter
/// of the two, so a lit cell fades over frames instead of going out at once.
pub fn persist(now: u32, last: u32, persist: u32) -> u32 {
    let ch = |s: u32| {
        let held = ((last >> s) & 0xFF) * persist / 256;
        ((now >> s) & 0xFF).max(held) << s
    };
    ch(16) | ch(8) | ch(0)
}

/// `c` at `k` of 256 of its brightness.
pub fn scale(c: u32, k: u32) -> u32 {
    let ch = |s: u32| ((((c >> s) & 0xFF) * k / 256) & 0xFF) << s;
    ch(16) | ch(8) | ch(0)
}

/// What the grade keeps between frames: the last graded frame, for the trail.
#[derive(Default)]
pub struct Grade {
    last: Vec<u32>,
    size: (usize, usize),
}

impl Grade {
    /// Grade the `w` by `h` pixels of `px`, rows `stride` apart, in `theme`.
    pub fn apply(&mut self, theme: &CityTheme, px: &mut [u32], stride: usize, (w, h): (usize, usize)) {
        let trail = theme.persist > 0 && self.ready(w, h);
        for y in 0..h {
            let dim = if theme.scanline > 0 && y % 2 == 1 { 256 - theme.scanline } else { 256 };
            for x in 0..w {
                let Some(p) = px.get_mut(y * stride + x) else { return };
                let mut c = match theme.mono {
                    Some(ink) => tone(*p, ink, theme.keep_alarm, theme.lift),
                    None => *p & 0x00FF_FFFF,
                };
                if trail {
                    let held = &mut self.last[y * w + x];
                    c = persist(c, *held, theme.persist);
                    *held = c;
                }
                if dim != 256 {
                    c = scale(c, dim);
                }
                *p = (*p & 0xFF00_0000) | c;
            }
        }
    }

    /// Whether the buffer of the trail is the size of the frame, made so if the heap
    /// has room; without room the theme is drawn with no trail.
    fn ready(&mut self, w: usize, h: usize) -> bool {
        if self.size == (w, h) {
            return true;
        }
        self.last.clear();
        if self.last.try_reserve_exact(w * h).is_err() {
            self.size = (0, 0);
            return false;
        }
        self.last.resize(w * h, 0);
        self.size = (w, h);
        true
    }
}
