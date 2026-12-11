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
//! over the whole list (sealed_rule.rs). A disk edit cannot add a root, and
//! a list that fails its check loads empty and is recorded, never partly.

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use super::release::ReleaseError;
use super::release_rule::{Pin, MAX_RELEASE};
use super::sealed_rule::{after_restore, decode, encode, BODY_LEN};
use super::table::TABLE;
use crate::crypto::hash::hmac_sha256;
use crate::security::local_build::rules::LOCAL_CEILING;
use crate::security::tpm::machine_key::derive_for_kernel;
use crate::security::{log_security_event, AuditSeverity};

/// The list and its seal.
pub const SEALED_LEN: usize = BODY_LEN + 32;

/// One restore a boot, before any release is enrolled: a later one could
/// bring back a root the person removed since.
static RESTORED: AtomicBool = AtomicBool::new(false);

/// The generation of the last list sealed: each seal takes the next, and a
/// restore lifts it to the one it read, so a later list is told apart from
/// an earlier one in the record.
static GENERATION: AtomicU64 = AtomicU64::new(0);

fn seal(body: &[u8]) -> Option<[u8; 32]> {
    let key = derive_for_kernel(b"dev_roots/release_list").ok()?;
    Some(hmac_sha256(&key, body))
}

fn app_ok(raw: &[u8]) -> bool {
    let mut out = [0u8; crate::security::workbench::ask::MAX_APP];
    crate::security::workbench::ask::app_named(raw, &mut out) == Some(raw.len())
}

/// The release roots held now, sealed for the caller to keep under the
/// next generation; None when this machine has no key to seal with, and the
/// roots last this boot. Called once for each enrol (op 11) and removal
/// (op 13).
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
    Some(out)
}

/// Enrol again every release root `list` keeps, all or none; how many.
pub fn restore_list(list: &[u8; SEALED_LEN]) -> Result<usize, ReleaseError> {
    if RESTORED.swap(true, Ordering::SeqCst) {
        return Err(ReleaseError::Again);
    }
    let Some(want) = seal(&list[..BODY_LEN]) else {
        return Err(ReleaseError::NoKey);
    };
    let differs = want.iter().zip(&list[BODY_LEN..]).fold(0u8, |acc, (a, b)| acc | (a ^ b));
    let kept = if differs == 0 { decode(&list[..BODY_LEN], LOCAL_CEILING, app_ok) } else { None };
    let Some(kept) = kept else {
        return refused("its seal or its layout does not check");
    };
    let mut table = TABLE.lock();
    if table.roots.iter().any(|s| s.used && s.pin.is_some()) {
        return Err(ReleaseError::Again);
    }
    let free = table.roots.iter().filter(|s| !s.used).count();
    let clash = kept.roots[..kept.n].iter().any(|(r, _)| table.find(r).is_some());
    if clash || free < kept.n {
        drop(table);
        return refused("a root is already held, or the table has no room");
    }
    for (root, pin) in kept.roots[..kept.n].iter() {
        // Room and absence were checked under this same lock.
        let _ = table.insert_pinned(*root, *pin);
    }
    drop(table);
    crate::security::admission_cache::forget_all();
    let _ = GENERATION.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |g| {
        Some(after_restore(g, kept.generation))
    });
    let line = alloc::format!(
        "kept release roots restored: generation {}, {} roots",
        kept.generation,
        kept.n
    );
    log_security_event("dev_roots.release", AuditSeverity::Info, line, None, None, None);
    Ok(kept.n)
}

fn refused(why: &str) -> Result<usize, ReleaseError> {
    let line = alloc::format!("kept release roots refused, none loaded: {why}");
    log_security_event("dev_roots.release", AuditSeverity::Warning, line, None, None, None);
    Err(ReleaseError::Refused)
}
