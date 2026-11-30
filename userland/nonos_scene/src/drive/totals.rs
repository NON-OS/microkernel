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

//! What the caller samples from the machine, as running totals.

#[derive(Clone, Copy, Default, Debug)]
pub struct Totals {
    pub switches: u64,
    pub ipc: u64,
    pub net_in: u64,
    pub net_out: u64,
    pub at_ms: u64,
    /// Scheduler ticks every capsule has run, summed, and ticks since boot.
    pub busy: u64,
    pub ticks: u64,
}
