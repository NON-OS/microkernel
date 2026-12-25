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

//! When the shell follows the compositor's canvas to a new size
//! (server/canvas.rs): at once on a change, and after a refusal not again for
//! the same size until `WAIT_TICKS` ticks went by, so four screen sized
//! backings are not mapped and given back every second while memory is
//! short. Each size refused is said once.

/// Ticks between tries at a size that was refused.
pub const WAIT_TICKS: u8 = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CanvasFollow {
    /// The size last refused, and the ticks left before it is tried again.
    refused: Option<((u32, u32, u32), u8)>,
}

impl CanvasFollow {
    /// Whether to try moving the desktop to `canvas` now, `shown` the size
    /// it has. A tick that waits counts down.
    pub fn due(&mut self, shown: (u32, u32, u32), canvas: (u32, u32, u32)) -> bool {
        if canvas == shown || canvas.0 == 0 || canvas.1 == 0 {
            self.refused = None;
            return false;
        }
        match &mut self.refused {
            Some((size, left)) if *size == canvas && *left > 0 => {
                *left -= 1;
                false
            }
            _ => true,
        }
    }

    /// `canvas` was refused; whether that is news to say.
    pub fn refused(&mut self, canvas: (u32, u32, u32)) -> bool {
        let news = self.refused.map(|(size, _)| size) != Some(canvas);
        self.refused = Some((canvas, WAIT_TICKS));
        news
    }

    /// The desktop is the canvas's size.
    pub fn followed(&mut self) {
        self.refused = None;
    }
}
