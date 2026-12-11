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
//! A person, sized to the zoom: legs, a body in their colour lit from the
//! left, and a head, standing with their feet at (x, y).

use super::frame::{mix, Frame};

pub fn figure(f: &mut Frame, x: i32, y: i32, hw: i32, c: u32) {
    let s = (hw / 8).max(1);
    let legs = s * 2;
    let body = s * 3;
    f.rect(x, y - legs, s, legs, 0xFF1C_1E28);
    f.rect(x + s, y - legs, s, legs, 0xFF24_2632);
    f.rect(x, y - legs - body, s, body, c);
    f.rect(x + s, y - legs - body, s, body, mix(c, 0xFF00_0000, 90));
    f.rect(x, y - legs - body - s * 2, s * 2, s * 2 - (s > 1) as i32, 0xFFE8_C8A8);
}
