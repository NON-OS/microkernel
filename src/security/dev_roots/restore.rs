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

//! The kept list of release roots enrolled again, once a boot (op 14). The
//! keyring hands in the bytes the shell kept on the disk, or none when
//! there is no file; that one call opens enrolment for the boot
//! (`restored`), so a store that asks first is told to wait rather than
//! lose every kept root to a restore refused later. Neither the keyring nor
//! the shell reads the bytes: the seal checked here is the only check.

use core::sync::atomic::{AtomicBool, Ordering};

use super::early_rule::record_once;
use super::release::ReleaseError;
use super::sealed::{app_ok, seal, GENERATION, SEALED_LEN};
use super::sealed_rule::{after_restore, decode, BODY_LEN};
use super::table::TABLE;
use crate::security::local_build::rules::LOCAL_CEILING;
use crate::security::{log_security_event, AuditSeverity};

/// Set by the one restore of this boot: a later one could bring back a
/// root the person removed since.
static RESTORED: AtomicBool = AtomicBool::new(false);

/// Set once the early refusal below was recorded this boot.
static EARLY_NOTED: AtomicBool = AtomicBool::new(false);

/// Whether op 14 was called this boot, which ASK_ENROL waits for.
pub fn restored() -> bool {
    RESTORED.load(Ordering::SeqCst)
}

/// ASK_ENROL was refused for want of op 14: one record a boot.
pub fn refused_early() {
    record_once(&EARLY_NOTED, |line| {
        let line = alloc::string::String::from(line);
        log_security_event("dev_roots.release", AuditSeverity::Warning, line, None, None, None);
    });
}

/// What the keyring hands in at op 14.
pub enum Given {
    /// No file on the disk.
    None,
    /// Bytes of another length than a sealed list.
    Misshapen,
    List([u8; SEALED_LEN]),
}

/// Enrol again every release root the list keeps, all or none; how many.
/// No file, and a machine with no key to check a list with, restore
/// nothing and are recorded each in its own words; every first call counts.
pub fn restore_list(given: Given) -> Result<usize, ReleaseError> {
    if RESTORED.swap(true, Ordering::SeqCst) {
        return Err(ReleaseError::Again);
    }
    let list = match given {
        Given::None => return Ok(restored_none("no saved list")),
        Given::Misshapen => return refused("its length is not that of a kept list"),
        Given::List(l) => l,
    };
    let Some(want) = seal(&list[..BODY_LEN]) else {
        return Ok(restored_none("no machine key, so no saved list can be checked"));
    };
    let differs = want.iter().zip(&list[BODY_LEN..]).fold(0u8, |acc, (a, b)| acc | (a ^ b));
    let kept = if differs == 0 { decode(&list[..BODY_LEN], LOCAL_CEILING, app_ok) } else { None };
    let Some(kept) = kept else {
        return refused("its seal or its layout does not check");
    };
    let mut table = TABLE.lock();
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

fn restored_none(why: &str) -> usize {
    let line = alloc::format!("kept release roots: none restored, {why}");
    log_security_event("dev_roots.release", AuditSeverity::Info, line, None, None, None);
    0
}

fn refused(why: &str) -> Result<usize, ReleaseError> {
    let line = alloc::format!("kept release roots refused, none loaded: {why}");
    log_security_event("dev_roots.release", AuditSeverity::Warning, line, None, None, None);
    Err(ReleaseError::Refused)
}
