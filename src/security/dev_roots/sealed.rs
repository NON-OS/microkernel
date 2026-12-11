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

//! The kept list of release roots, sealed so it survives a reboot as the
//! local root does: an HMAC under a machine key only this kernel derives,
//! over the whole list (sealed_rule.rs). A disk edit cannot add a root;
//! restore.rs loads a list that checks, all or none.

use core::sync::atomic::{AtomicU64, Ordering};

use super::latest::keep;
use super::release_rule::{Pin, MAX_RELEASE};
use super::sealed_rule::{encode, BODY_LEN};
use super::table::TABLE;
use crate::crypto::hash::hmac_sha256;
use crate::security::hardening::memory_sanitization::secure_zero_slice;
use crate::security::tpm::machine_key::derive_for_kernel;

/// The list and its seal.
pub const SEALED_LEN: usize = BODY_LEN + 32;

/// The generation of the last list sealed: each seal takes the next, and a
/// restore lifts it to the one it read, so a later list is told apart from
/// an earlier one in the record.
pub(super) static GENERATION: AtomicU64 = AtomicU64::new(0);

/// The seal key, wiped with volatile stores when it goes out of scope.
struct SealKey([u8; 32]);

impl Drop for SealKey {
    fn drop(&mut self) {
        secure_zero_slice(&mut self.0);
    }
}

pub(super) fn seal(body: &[u8]) -> Option<[u8; 32]> {
    let key = SealKey(derive_for_kernel(b"dev_roots/release_list").ok()?);
    Some(hmac_sha256(&key.0, body))
}

pub(super) fn app_ok(raw: &[u8]) -> bool {
    let mut out = [0u8; crate::security::workbench::ask::MAX_APP];
    crate::security::workbench::ask::app_named(raw, &mut out) == Some(raw.len())
}

/// The release roots held now, sealed under the next generation and kept
/// in memory for the keyring to read (latest.rs); None when this
/// machine has no key to seal with, and the roots last this boot. Called
/// once for each enrol (op 11) and removal (op 13).
pub fn sealed_list() -> Option<[u8; SEALED_LEN]> {
    let mut held =
        [([0u8; 32], Pin { caps: 0, release: 0, app: [0; 32], app_len: 0 }); MAX_RELEASE];
    let mut n = 0;
    for s in TABLE.lock().roots.iter().filter(|s| s.used) {
        // The table holds no more than MAX_RELEASE (table::release_full).
        if let (Some(pin), true) = (s.pin, n < MAX_RELEASE) {
            held[n] = (s.root, pin);
            n += 1;
        }
    }
    let generation = GENERATION.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
    let body = encode(generation, &held[..n])?;
    let mac = seal(&body)?;
    let mut out = [0u8; SEALED_LEN];
    out[..BODY_LEN].copy_from_slice(&body);
    out[BODY_LEN..].copy_from_slice(&mac);
    keep(out, generation);
    Some(out)
}
