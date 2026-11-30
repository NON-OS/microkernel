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

//! What MkTpmOwner's STATE reports: whether the owner and lockout
//! authorisations are set, and whether the floor pair is defined and is the
//! loader's, checked on the TPM's own answer.

use super::pair_names::{definition, is_ours, BASE, COUNTER};
use super::permanent::{permanent, LOCKOUT_AUTH_SET, OWNER_AUTH_SET};
use super::read_public::read_public;
use crate::security::tpm::device_secret::{p256_name, release_key};
use crate::security::tpm::machine_key::KeyError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnerState {
    pub owner_auth_set: bool,
    pub lockout_auth_set: bool,
    /// Both indices are defined and both are the loader's definition under
    /// this kernel's release key. False when the kernel has no release key.
    pub pair_ours: bool,
}

impl OwnerState {
    /// The STATE word: bit 0 ownerAuthSet, bit 1 lockoutAuthSet, bit 2 the
    /// pair passes the name check.
    pub fn word(&self) -> u64 {
        u64::from(self.owner_auth_set) | u64::from(self.lockout_auth_set) << 1 | u64::from(self.pair_ours) << 2
    }
}

/// Whether both floor indices are the loader's.
pub(super) fn pair_ours() -> Result<bool, KeyError> {
    let Some((x, y)) = release_key() else {
        return Ok(false);
    };
    let key_name = p256_name(&x, &y);
    for index in [COUNTER, BASE] {
        let Some(found) = read_public(index)? else {
            return Ok(false);
        };
        let Some(expected) = definition(index, &key_name) else {
            return Ok(false);
        };
        if !is_ours(&found.public, &found.name, &expected) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The owner state of this machine's TPM now.
pub fn state() -> Result<OwnerState, KeyError> {
    let bits = permanent()?;
    Ok(OwnerState {
        owner_auth_set: bits & OWNER_AUTH_SET != 0,
        lockout_auth_set: bits & LOCKOUT_AUTH_SET != 0,
        pair_ours: pair_ours()?,
    })
}
