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

//! E, where the figure stands: at the console it steps into the shell, at
//! the signboard it opens the panel, at the lectern the almanac, at the
//! stall the market. An open panel is closed by E or Esc,
//! and by walking, which works with it open. Esc with nothing open skips
//! the first-start walkthrough.

use nonos_app_skeleton::KEY_ESC;
use nonos_scene::Spot;

use super::guide::Step;
use super::World;

impl World {
    /// Act on a key going down. True when it did something to repaint.
    pub(super) fn act(&mut self, code: u32) -> bool {
        let e = matches!(char::from_u32(code), Some('e' | 'E'));
        if self.panel.open && (e || code == KEY_ESC) {
            self.panel.open = false;
            return true;
        }
        if code == KEY_ESC {
            return self.guide.pass(Step::Done);
        }
        if !e {
            return false;
        }
        match self.scene.as_ref().and_then(|s| s.spot()) {
            Some(Spot::Console) => {
                self.guide.pass(Step::Console);
                self.open_door(true, nonos_libc::mk_uptime_ms());
            }
            Some(Spot::Book) => {
                self.held = 0;
                self.book.open();
            }
            Some(Spot::Stall) => {
                self.held = 0;
                self.shop.open();
            }
            Some(Spot::Sign) => {
                self.guide.pass(Step::Sign);
                self.panel.open = true;
            }
            // Placed on the street (spot.rs) ahead of their own panel; E
            // here does nothing yet rather than claim a feature that is
            // not built.
            Some(Spot::Board) | Some(Spot::Door) | None => return false,
        }
        true
    }

    /// True once, when the first-start walkthrough has been finished or
    /// skipped, for the preferences to remember.
    pub fn take_walked(&mut self) -> bool {
        self.guide.take_finished()
    }
}
