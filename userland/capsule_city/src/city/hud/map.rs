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
//! picked one ringed, the stretch on screen bracketed, and the owner.

use city_scene::street::SQUARE;
use city_scene::{Owner, Scene};
use nonos_app_skeleton::PaintBuffer;
use nonos_city::render::palette::{agent, GOLD};
use nonos_city::City;

use super::slider;
use super::style::*;

/// The bar height, and how much of the foot of the screen the bar, the
/// time slider and the key line under it take together.
pub const HIGH: u32 = 26;
pub const FOOT: u32 = MARGIN + slider::HEIGHT + 22 + 10 + HIGH + 8;

pub fn paint(fb: &mut PaintBuffer, city: &City, scene: &Scene, owner: &Owner, picked: usize) {
    let Some(y) = fb.height.checked_sub(MARGIN + slider::HEIGHT + 22 + 10 + HIGH) else { return };
    let (x, w) = (MARGIN, fb.width.saturating_sub(2 * MARGIN));
    let len = scene.street.len.max(1);
    if w < 40 {
        return;
    }
    glass(fb, x, y, w, HIGH);
    let inner = (w - 2 * PAD) as i64;
    let at = |s: i64| x + PAD + (s.clamp(0, len) * inner / len) as u32;
    let mid = y + HIGH / 2;
    fb.fill_rect(at(0), mid - 2, at(SQUARE) - at(0), 4, GOLD);
    for (i, &from) in scene.street.districts.iter().enumerate() {
        let to = scene.street.districts.get(i + 1).copied().unwrap_or(len);
        let shade = if i % 2 == 0 { 0xFF3A_4866 } else { 0xFF2A_3450 };
        fb.fill_rect(at(from), mid - 1, (at(to) - at(from)).max(1), 2, shade);
    }
    let (from, to) = (at(scene.cam), at(scene.cam + scene.canvas.w as i64));
    fb.fill_rect(from, y + 4, 1, HIGH - 8, ACCENT);
    fb.fill_rect(to.saturating_sub(1), y + 4, 1, HIGH - 8, ACCENT);
    for f in &scene.figures {
        let Some(a) = city.agents.get(f.agent) else { continue };
        if f.agent == picked {
            fb.ring(at(f.x), mid, 6, 2, INK);
        }
        fb.circle(at(f.x), mid, 3, agent(a.id));
    }
    let o = at(owner.at());
    for i in 0..6 {
        fb.fill_rect(o.saturating_sub(i), mid - 10 + i, 2 * i + 1, 1, INK);
    }
}
