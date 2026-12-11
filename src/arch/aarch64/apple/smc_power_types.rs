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

//! The SMC power key and its values (smc_power.rs).

use super::smc_types::key;

pub const MBSE: u32 = key(b"MBSE");
/// How long the act may take before it counts as failed (Linux: 100 ms).
pub const SETTLE_NS: u64 = 100_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Power {
    Off,
    Restart,
}

impl Power {
    pub const fn notice(self) -> &'static [u8; 4] {
        match self {
            Power::Off => b"offw",
            Power::Restart => b"rest",
        }
    }

    pub const fn act(self) -> &'static [u8; 4] {
        match self {
            Power::Off => b"off1",
            Power::Restart => b"phra",
        }
    }
}

/// The bytes of a value as they go in the shared buffer.
pub const fn shmem_value(name: &[u8; 4]) -> [u8; 4] {
    key(name).to_le_bytes()
}
