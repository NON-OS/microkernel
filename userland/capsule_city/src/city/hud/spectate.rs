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

pub const WIDTH: u32 = 340;

pub fn paint(fb: &mut PaintBuffer, city: &City) {
    let x = (fb.width.saturating_sub(WIDTH)) / 2;
    let y = MARGIN;
    glass(fb, x, y, WIDTH, 64);
    fb.text_ttf((x + PAD) as i32, (y + PAD) as i32, "Spectate", INK, BODY);
    let line = if city.agora.visits == 0 {
        "No city visited yet: peers met in the Agora appear here"
    } else {
        "Pick a city met in the Agora to walk it"
    };
    fb.text_ttf((x + PAD) as i32, (y + PAD + 20) as i32, line, MUTED, SMALL);
}
