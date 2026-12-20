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

//! HPET register bit layouts: `gcap_bits` and `timer_bits`, plus
//! femtosecond constants that bound a valid counter period
//! (`MIN_PERIOD_FS`, `MAX_PERIOD_FS`).

pub mod gcap_bits {
    pub const NUM_TIM_CAP_SHIFT: u64 = 8;
    pub const VENDOR_ID_SHIFT: u64 = 16;
}

pub mod timer_bits {
    pub const INT_ROUTE_SHIFT: u64 = 9;
}

pub const FEMTOSECONDS_PER_SECOND: u64 = 1_000_000_000_000_000;
pub const MIN_PERIOD_FS: u64 = 100_000;
pub const MAX_PERIOD_FS: u64 = 100_000_000_000_000;
