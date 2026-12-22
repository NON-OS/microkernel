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

//! Entropy word reads: `get_entropy64_secure` takes the CPU entropy or
//! random instruction or fails, and `get_tsc_entropy` mixes a counter
//! with the cycle counter.

use super::super::error::EntropyError;
use super::super::hardware::{cpu_entropy64, cpu_random64, read_cycle_counter};
use super::super::state::ENTROPY_COUNTER;
use core::sync::atomic::Ordering;

pub fn get_entropy64_secure() -> Result<u64, EntropyError> {
    if let Some(v) = cpu_entropy64() {
        return Ok(v);
    }
    if let Some(v) = cpu_random64() {
        return Ok(v);
    }
    Err(EntropyError::HardwareFailure)
}

pub fn get_tsc_entropy() -> u64 {
    let counter = ENTROPY_COUNTER.fetch_add(1, Ordering::SeqCst);
    counter ^ read_cycle_counter()
}
