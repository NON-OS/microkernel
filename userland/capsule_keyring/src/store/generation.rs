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

//! Which run of the keyring made a key id. An id carries the generation of
//! the run that made it in its top sixteen bits; each run draws its own, so
//! after a restart an id a capsule still holds is told apart from a wrong
//! one, and is refused as stale rather than read as another key's.

use super::types::{Store, StoreError};

impl Store {
    /// The generation ids made from now on carry; never 0 once the keyring
    /// serves (runner.rs), so an id of a run that set none is stale too.
    pub fn set_generation(&mut self, generation: u16) {
        self.generation = generation;
    }

    /// The generation of a new run: drawn from entropy when the draw came,
    /// else folded from what differs between runs (`fallback`); never 0.
    pub fn pick_generation(drawn: Option<u16>, fallback: u32) -> u16 {
        let g = drawn.unwrap_or((fallback ^ (fallback >> 16)) as u16);
        if g == 0 {
            1
        } else {
            g
        }
    }

    /// Whether `id` was made by another run of the keyring.
    pub fn stale(&self, id: u32) -> bool {
        (id >> 16) as u16 != self.generation
    }

    /// The refusal for an id with no entry: stale when another run made it.
    pub(super) fn missing(&self, id: u32) -> StoreError {
        if self.stale(id) {
            StoreError::Stale
        } else {
            StoreError::NotFound
        }
    }
}
