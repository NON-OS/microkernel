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
//! Spectate: the cities this one has visited over Nym, read-only. Until a
//! visit has been made the panel says so and where visits come from.

use nonos_app_skeleton::PaintBuffer;
use nonos_city::City;

use super::style::*;

pub fn paint(fb: &mut PaintBuffer, city: &City, replaying: bool) {
    paint_at(fb, city, super::layout::spectate(fb.width, replaying));
}

/// The panel in the rectangle `r`.
pub fn paint_at(fb: &mut PaintBuffer, city: &City, (x, y, w, h): super::layout::Rect) {
    glass(fb, x, y, w, h);
    fb.text_ttf((x + pad()) as i32, (y + pad()) as i32, "Spectate", ink(), body());
    let line = if city.agora.visits == 0 {
        "No city visited yet: peers met in the Agora appear here"
    } else {
        "Pick a city met in the Agora to walk it"
    };
    fb.text_ttf((x + pad()) as i32, (y + pad() + px(20)) as i32, line, muted(), small());
}
