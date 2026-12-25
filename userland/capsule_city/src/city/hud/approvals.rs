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
//! Above the agents in Command: the sealed suites awaiting the user, the
//! one that waited longest named, Y to approve it and N to refuse.

use alloc::format;

use nonos_app_skeleton::PaintBuffer;
use nonos_city::City;

use super::style::*;

pub fn paint(fb: &mut PaintBuffer, city: &City, x: u32, y: u32) {
    let waiting = city.hall.pending.len();
    glass(fb, x, y, super::agents::width(), px(60));
    let (lx, ly) = ((x + pad()) as i32, (y + px(12)) as i32);
    match city.hall.pending.values().next() {
        Some(suite) => {
            fb.text_ttf(lx, ly, &format!("{waiting} sealed suite(s) awaiting you"), gold(), body());
            fb.text_ttf(
                lx,
                ly + off(20),
                &format!("{suite}   Y approve  N refuse"),
                muted(),
                small(),
            );
        }
        None => {
            fb.text_ttf(lx, ly, "No sealed suite awaits you", ink(), body());
            fb.text_ttf(
                lx,
                ly + off(20),
                "Suites arrive when a task graph is sealed",
                muted(),
                small(),
            );
        }
    }
}
