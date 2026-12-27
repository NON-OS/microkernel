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

//! Which bus a client's request goes to, when the driver serves several
//! controllers. A client stays on the bus it sits on while it still reaches
//! something there; else it goes to the bus where it would reach a device,
//! the one with the fewest clients first, and sits there, so a touchpad
//! driver and a keyboard driver whose devices sit on two controllers each sit
//! on their own. A client that reaches nothing anywhere stays where it sits, or goes
//! to the first bus, and is refused there as before.

use crate::driver::Driver;

/// The most controllers one driver serves: the I2C controllers of a laptop
/// that carry its touchpad, keyboard and touch screen.
pub const MAX_BUSES: usize = 4;

pub fn bus_for(buses: &[Driver], pid: u32) -> Option<&Driver> {
    let sits = |b: &&Driver| b.seats.get().seated(pid);
    if let Some(b) = buses.iter().filter(sits).find(|b| !b.reach_for(pid).is_empty()) {
        return Some(b);
    }
    let open = buses.iter().filter(|b| !sits(b) && !b.peek_for(pid).is_empty());
    if let Some(b) = open.min_by_key(|b| b.seats.get().clients()) {
        // Seated now, so the next client counts it.
        let _ = b.reach_for(pid);
        return Some(b);
    }
    buses.iter().find(sits).or(buses.first())
}
