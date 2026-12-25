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
//! The map of the street in Street: a bar over the time slider with the
//! whole street from the square of the hall to its east end, each district a
//! stretch of its own shade, every agent a dot of its colour with the
//! picked one ringed, the stretch on screen bracketed, and the user.

use city_scene::street::SQUARE;
use city_scene::{Owner, Scene};
use nonos_app_skeleton::PaintBuffer;
use nonos_city::render::palette::{agent, GOLD};
use nonos_city::City;

use super::slider;
use super::style::*;

/// The height of the bar, logical.
const HIGH: u32 = 26;

/// How much of the foot of the screen the bar, the time slider and the key
/// line under it take together, at the scale of the display, on a screen
/// wide enough for the keys on one line.
#[cfg(test)]
pub fn foot() -> u32 {
    foot_at(u32::MAX)
}

/// The foot on a screen `width` wide, where the keys may take more lines.
pub fn foot_at(width: u32) -> u32 {
    margin() + slider::height(width) + px(super::keys::band(width) + 10 + HIGH + 8)
}

pub fn paint(fb: &mut PaintBuffer, city: &City, scene: &Scene, owner: &Owner, picked: usize) {
    let high = px(HIGH);
    let keys = super::keys::band(fb.width);
    let Some(y) = fb.height.checked_sub(margin() + slider::height(fb.width) + px(keys + 10) + high)
    else {
        return;
    };
    let (x, w) = (margin(), fb.width.saturating_sub(2 * margin()));
    let len = scene.street.len.max(1);
    if w < px(40) {
        return;
    }
    glass(fb, x, y, w, high);
    let inner = (w - 2 * pad()) as i64;
    let at = |s: i64| x + pad() + (s.clamp(0, len) * inner / len) as u32;
    let mid = y + high / 2;
    fb.fill_rect(at(0), mid - px(2), at(SQUARE) - at(0), px(4), GOLD);
    for (i, &from) in scene.street.districts.iter().enumerate() {
        let to = scene.street.districts.get(i + 1).copied().unwrap_or(len);
        let shade = districts()[i % 2];
        fb.fill_rect(at(from), mid - px(1), (at(to) - at(from)).max(1), px(2), shade);
    }
    let (from, to) = (at(scene.cam), at(scene.cam + scene.canvas.w as i64));
    let hair = px(1);
    fb.fill_rect(from, y + px(4), hair, high - px(8), accent());
    fb.fill_rect(to.saturating_sub(hair), y + px(4), hair, high - px(8), accent());
    for f in &scene.figures {
        let Some(a) = city.agents.get(f.agent) else { continue };
        if f.agent == picked {
            fb.ring(at(f.x), mid, px(6), px(2), ink());
        }
        fb.circle(at(f.x), mid, px(3), agent(a.id));
    }
    let o = at(owner.at());
    for i in 0..px(6) {
        fb.fill_rect(o.saturating_sub(i), mid - px(10) + i, 2 * i + 1, 1, ink());
    }
}
