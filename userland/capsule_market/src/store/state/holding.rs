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

//! Where a listing is held: the operator catalogue, then the indexes
//! published on this machine.

use super::{Accepted, Store};

impl Store {
    /// Every source, the operator catalogue first.
    pub fn sources(&self) -> impl Iterator<Item = &Accepted> {
        self.accepted.iter().chain(self.local.iter())
    }

    /// The source that lists `listing_id`.
    pub fn holding(&self, listing_id: &str) -> Option<&Accepted> {
        self.sources().find(|a| a.index.entries.iter().any(|e| e.listing_id == listing_id))
    }
}
