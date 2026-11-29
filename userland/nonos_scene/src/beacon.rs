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
//! The console's antenna carries a beacon for the anonymity network
//! (`Inputs::net`): green and steady while the Nym mixnet holds a gateway,
//! amber and blinking slowly while its client is up with none, red while
//! it is not running at all. Seen from anywhere the console is on screen.

use crate::spot::{place, Spot};
use crate::Renderer;

/// The beacon's colour for each state: not running, no gateway, linked.
const COLOURS: [[u8; 3]; 3] = [[255, 52, 72], [255, 176, 40], [70, 255, 150]];
/// Where the antenna stands from the console, and how tall it is.
const FROM_CONSOLE: f32 = -30.0;
const TIP: i64 = 96;
/// Blinks a second while waiting for a gateway.
const BLINK: f32 = 0.8;

impl Renderer {
    pub(crate) fn draw_beacon(&mut self, net: u8, cam: i64, g: i64) {
        let state = (net as usize).min(2);
        if state == 1 && (self.t * BLINK * 2.0) as usize % 2 == 1 {
            return;
        }
        let x = (place(Spot::Console) + FROM_CONSOLE) as i64 - cam + 1;
        let y = g - TIP - 1;
        let c = COLOURS[state];
        // A two-pixel lamp, and its glow a pixel round it.
        for (dx, dy, k) in [(0, 0, 256), (1, 0, 256), (0, 1, 256), (1, 1, 256)] {
            self.canvas.blend(x + dx, y + dy, c, k);
        }
        for (dx, dy) in [(-1, 0), (2, 0), (-1, 1), (2, 1), (0, -1), (1, -1), (0, 2), (1, 2)] {
            self.canvas.blend(x + dx, y + dy, c, 90);
        }
    }
}
