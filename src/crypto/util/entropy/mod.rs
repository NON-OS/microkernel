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

//! The entropy layer: CPU tap detection, a latched source record and the
//! collection functions for entropy and random words.

mod collect;
mod hardware;
mod state;

pub use collect::{
    fill_entropy, fill_random, gather_entropy, get_entropy, get_random_u64, rand_u32, rand_u64,
};
pub use hardware::{has_hardware_rng, init};
