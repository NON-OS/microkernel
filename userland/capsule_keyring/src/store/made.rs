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
//! Which wallet a creation request made (server/new_wallet.rs).

use super::types::{KeyType, Store};

/// The last wallet made for `owner`, and the ticket that asked for it.
pub(in crate::store) struct Made {
    pub(in crate::store) owner: u32,
    ticket: u64,
    id: u32,
}

impl Store {
    /// The wallet last made for `owner` and its ticket, while it is held.
    pub fn made(&self, owner: u32) -> Option<(u64, u32)> {
        let made = self.made.iter().find(|m| m.owner == owner)?;
        let entry = self.entries.get(&made.id)?;
        let whole = entry.owner_pid == owner && entry.key_type == KeyType::Secp256k1Eth;
        whole.then_some((made.ticket, made.id))
    }

    /// Note that `ticket` made `id` for `owner`, in place of its last one.
    pub fn note_made(&mut self, owner: u32, ticket: u64, id: u32) {
        self.made.retain(|m| m.owner != owner);
        self.made.push(Made { owner, ticket, id });
    }
}
