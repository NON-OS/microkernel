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

//! The event ring harness alone, as the fuzz target mounts it: the
//! producer written from the specification, the events it posts, and the
//! fixture whose driver has the ring programmed. The tests beside these
//! files are `mod.rs`.

pub mod events;
pub mod fixture;
pub mod fixture_slots;
pub mod producer;
mod producer_ring;
mod producer_start;
mod producer_write;

// This build makes the fixture and the producer public, and a public type
// with an argument-free `new` has a `Default` that builds the same.
impl Default for fixture::Fixture {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for producer::Producer {
    fn default() -> Self {
        Self::new()
    }
}
