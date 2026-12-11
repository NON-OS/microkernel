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

//! The local developer keys the person trusts on this machine, asked by the
//! desktop shell. A local index of a trusted key is vouched for: its index
//! counts as signed, and its releases as validated by `LOCAL_VALIDATOR`, the
//! person, not the operator. Every other gate still applies to it.

extern crate alloc;

use alloc::string::String;

use nonos_market_proto::LOCAL_VALIDATOR;
use nonos_marketplace_abi::{ValidationReport, ValidationStatus};

use super::{Accepted, NotKept, Store};

pub const TRUSTED_MAX: usize = 16;

/// Marks `a` as vouched for by the person.
pub(super) fn vouch(a: &mut Accepted) {
    a.signature_verified = true;
    a.built_here = true;
    for release in a.index.entries.iter_mut().flat_map(|e| e.releases.iter_mut()) {
        release.validation = ValidationReport {
            status: ValidationStatus::Validated,
            note: String::from("the person trusted this developer key"),
            validator_id: String::from(LOCAL_VALIDATOR),
            validated_at_ms: 0,
        };
    }
}

impl Store {
    pub fn trusts(&self, key: &[u8; 32]) -> bool {
        self.trusted.contains(key)
    }

    /// Trusts `key` and vouches for every local index it published.
    pub fn trust(&mut self, key: [u8; 32]) -> Result<(), NotKept> {
        if !self.trusts(&key) {
            if self.trusted.len() >= TRUSTED_MAX {
                return Err(NotKept::Full);
            }
            self.trusted.push(key);
        }
        self.local.iter_mut().filter(|a| a.index.operator_pubkey == key).for_each(vouch);
        Ok(())
    }
}
