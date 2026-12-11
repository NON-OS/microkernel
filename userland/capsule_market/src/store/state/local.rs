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

//! The listings published on this machine, held apart from the operator
//! catalogue: at most `LOCAL_MAX` indexes, a listing id in one source only,
//! and each local index replaced only by the key that published it, with a
//! higher serial, so an older blob cannot be replayed over a newer one.

extern crate alloc;

use alloc::vec::Vec;

use super::{Accepted, Store};
use crate::ingest::Verified;

pub const LOCAL_MAX: usize = 16;

/// Why a local index was not kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotKept {
    /// A listing id it names is held by the operator catalogue or another key.
    Held,
    /// `LOCAL_MAX` local indexes are kept already.
    Full,
    /// Its serial is not above the listing it would replace.
    Stale,
}

fn names_any(a: &Accepted, ids: &[&str]) -> bool {
    a.index.entries.iter().any(|e| ids.contains(&e.listing_id.as_str()))
}

impl Store {
    pub fn keep_local(&mut self, v: Verified) -> Result<(), NotKept> {
        let key = v.index.operator_pubkey;
        let ids: Vec<&str> = v.index.entries.iter().map(|e| e.listing_id.as_str()).collect();
        if self.accepted.as_ref().is_some_and(|a| names_any(a, &ids)) {
            return Err(NotKept::Held);
        }
        if self.local.iter().any(|a| names_any(a, &ids) && a.index.operator_pubkey != key) {
            return Err(NotKept::Held);
        }
        let at = self.local.iter().position(|a| names_any(a, &ids));
        let mut kept = Accepted {
            index: v.index,
            signature_verified: v.signature_verified,
            publisher_signature_verified: v.publisher_signature_verified,
            built_here: false,
        };
        if self.trusts(&key) {
            super::trust::vouch(&mut kept);
        }
        let full = self.local.len() >= LOCAL_MAX;
        match at.and_then(|at| self.local.get_mut(at)) {
            Some(slot) if slot.index.serial >= kept.index.serial => return Err(NotKept::Stale),
            Some(slot) => *slot = kept,
            None if full => return Err(NotKept::Full),
            None => self.local.push(kept),
        }
        Ok(())
    }
}
