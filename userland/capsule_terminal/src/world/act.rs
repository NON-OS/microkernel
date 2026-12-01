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

//! E, or up (W), where the figure stands, as a door is gone into in a
//! side-scroller: the console steps into the shell, the
//! signboard opens the panel (closed by E, Esc or walking off), the banner's
//! box the almanac, the stall the market, the hotel door the machine's apps,
//! the board this tab's jobs.
//! Esc with nothing open skips the first-start walkthrough.

use nonos_app_skeleton::{KEY_ESC, KEY_UP};
use nonos_scene::Spot;

use super::guide::Step;
use super::World;

#[path = "click.rs"]
mod click;
#[path = "use_spot.rs"]
mod use_spot;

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
        // Up goes in only at a place: anywhere else the street has no up.
        let up = code == KEY_UP || matches!(char::from_u32(code), Some('w' | 'W'));
        if !(e || up) {
            return false;
        }
        let spot = self.scene.as_ref().and_then(|s| s.spot());
        if spot.is_none() && up {
            return false;
        }
        super::log::pressed(spot);
        spot.is_some_and(|s| self.use_spot(s))
    }

    /// True once, when the first-start walkthrough has been finished or
    /// skipped, for the preferences to remember.
    pub fn take_walked(&mut self) -> bool {
        self.guide.take_finished()
    }
}
