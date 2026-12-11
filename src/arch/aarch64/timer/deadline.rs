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

//! Arms the EL1 physical timer to fire a given number of nanoseconds from now,
//! or turns it off.

use super::generic::current_count;
use super::physical::PhysicalTimer;
use super::state::frequency;

pub fn set_timer(ns: u64) {
    let freq = frequency();
    if freq == 0 {
        return;
    }
    let ticks = ns.saturating_mul(freq) / 1_000_000_000;
    let next = current_count().saturating_add(ticks);
    PhysicalTimer::set_compare_value(next);
    PhysicalTimer::enable();
}

pub fn disable_timer() {
    PhysicalTimer::disable();
}
