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

//! HPET register bit layouts: `gcap_bits`, `gconf_bits`, `timer_bits` and
//! `int_type`, plus femtosecond constants that bound a valid counter period
//! (`MIN_PERIOD_FS`, `MAX_PERIOD_FS`).

pub mod gcap_bits {
    pub const REV_ID_MASK: u64 = 0xFF;
    pub const NUM_TIM_CAP_SHIFT: u64 = 8;
    pub const NUM_TIM_CAP_MASK: u64 = 0x1F << NUM_TIM_CAP_SHIFT;
    pub const COUNT_SIZE_CAP: u64 = 1 << 13;
    pub const LEG_RT_CAP: u64 = 1 << 15;
    pub const VENDOR_ID_SHIFT: u64 = 16;
    pub const VENDOR_ID_MASK: u64 = 0xFFFF << VENDOR_ID_SHIFT;
    pub const COUNTER_CLK_PERIOD_SHIFT: u64 = 32;
}

pub mod gconf_bits {
    pub const ENABLE_CNF: u64 = 1 << 0;
    pub const LEG_RT_CNF: u64 = 1 << 1;
}

pub mod timer_bits {
    pub const RESERVED0: u64 = 1 << 0;
    pub const INT_TYPE_CNF: u64 = 1 << 1;
    pub const INT_ENB_CNF: u64 = 1 << 2;
    pub const TYPE_CNF: u64 = 1 << 3;
    pub const PER_INT_CAP: u64 = 1 << 4;
    pub const SIZE_CAP: u64 = 1 << 5;
    pub const VAL_SET_CNF: u64 = 1 << 6;
    pub const RESERVED1: u64 = 1 << 7;
    pub const MODE32_CNF: u64 = 1 << 8;
    pub const INT_ROUTE_SHIFT: u64 = 9;
    pub const INT_ROUTE_MASK: u64 = 0x1F << INT_ROUTE_SHIFT;
    pub const FSB_EN_CNF: u64 = 1 << 14;
    pub const FSB_INT_DEL_CAP: u64 = 1 << 15;
    pub const INT_ROUTE_CAP_SHIFT: u64 = 32;
}

pub mod int_type {
    pub const EDGE_TRIGGERED: u64 = 0;
    pub const LEVEL_TRIGGERED: u64 = 1;
}

pub const FEMTOSECONDS_PER_SECOND: u64 = 1_000_000_000_000_000;
pub const MIN_PERIOD_FS: u64 = 100_000;
pub const MAX_PERIOD_FS: u64 = 100_000_000_000_000;
