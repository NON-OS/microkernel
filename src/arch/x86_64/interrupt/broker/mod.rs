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

//! The vector space of the interrupt broker: the ISR entry table `ENTRIES` and
//! the slot and vector mapping over `BROKER_VEC_MIN` to `BROKER_VEC_MAX`.

pub mod isr;
pub mod vectors;

pub use isr::ENTRIES;
pub use vectors::{slot_of, vector_of, BROKER_VEC_COUNT, BROKER_VEC_MAX, BROKER_VEC_MIN};
