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

//! Whether the store takes a verified LISTING or TOMBSTONE: only above the
//! rank held for its id (store::rank), never a listing at or under a
//! tombstone seq, and no publisher past its limit.

use crate::error::Error;
use crate::record::{Kind, Record};
use crate::store::{rank, Store};

/// The most listings, and the most tombstones, one publisher key holds.
pub const PER_PUBLISHER: usize = 64;

impl Store {
    pub(crate) fn admit(&self, id: &[u8; 32], r: &Record) -> Result<(), Error> {
        if let Some(h) = self.items.get(id) {
            if rank(h.seq, h.kind) >= rank(r.seq, r.kind()) {
                let delisted = h.kind == Kind::Tombstone && r.kind() == Kind::Listing;
                return Err(if delisted { Error::Delisted } else { Error::Stale });
            }
            if h.kind == r.kind() {
                return Ok(());
            }
        }
        let held = self.items.values().filter(|h| h.publisher == r.publisher.ed25519 && h.kind == r.kind()).count();
        if held >= PER_PUBLISHER {
            return Err(Error::Limit);
        }
        Ok(())
    }
}
