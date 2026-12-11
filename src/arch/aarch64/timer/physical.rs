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

//! The EL1 physical timer (CNTP_*_EL0) and its relative-deadline helpers.

mod compare;
mod control;
mod pending;
mod relative;
mod tval;

pub struct PhysicalTimer;

pub fn set_physical_timer(ticks: u64) {
    PhysicalTimer::set_relative(ticks);
}

pub fn clear_physical_timer() {
    PhysicalTimer::disable();
}

pub fn physical_timer_pending() -> bool {
    PhysicalTimer::is_pending()
}
