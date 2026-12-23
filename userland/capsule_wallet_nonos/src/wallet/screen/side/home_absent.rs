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

//! Why the Private side has no pool to show, when it has none: the network
//! offers no pool, or no shield service runs on this computer.

use crate::wallet::state::State;

/// The sentence for a Private side with no pool, None when it has one.
pub fn absent(state: &State) -> Option<&'static str> {
    if crate::wallet::chain::current().pool.is_none() {
        return Some("This network has no private pool. Switch to Ethereum mainnet in Settings.");
    }
    if !state.shield.available() {
        return Some("The private wallet is not running on this computer. The Ethereum side works without it.");
    }
    None
}

/// Send and Notes on a network with no pool: the place, and why it is empty.
pub fn page(state: &State, fb: &mut nonos_app_skeleton::PaintBuffer) {
    use crate::wallet::look::{kind::Kind, pen};
    let c = super::frame::begin(state, fb);
    let sending = state.shield_ui.screen == crate::wallet::state::shield_ui::SHIELD_SEND;
    pen::plain(fb, c.x, c.y, Kind::Title, if sending { "Send privately" } else { "Notes" });
    let y = c.y + pen::line(Kind::Title) + pen::px(34);
    if let Some(why) = absent(state) {
        draw(fb, c.x, y, c.w * 56 / 100, why);
    }
}

/// The home of a side with no pool, from `y`; the y under it.
pub fn draw(fb: &mut nonos_app_skeleton::PaintBuffer, x: u32, y: u32, w: u32, why: &str) -> u32 {
    use crate::wallet::look::{kind::Kind, pen};
    pen::plain(fb, x, y, Kind::Over, "Private balance");
    let y = y + pen::line(Kind::Over) + pen::px(8);
    pen::plain(fb, x, y, Kind::Title, "Not available");
    let y = y + pen::line(Kind::Title) + pen::px(10);
    y + pen::wrapped(fb, x, y, w, Kind::Body, why, crate::wallet::look::ink::SOFT)
}
