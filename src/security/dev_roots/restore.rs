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
//! there is no file; that one call settles enrolment for the boot
//! (early_rule.rs), so a store that asks first is told to wait rather than
//! lose every kept root to a restore refused later. Neither the keyring nor
//! the shell reads the bytes: the seal checked in restore_rule.rs is the
//! only check. Each root restored is recorded, so a root removed in
//! Settings that comes back with an older copy of the list is seen.

use core::sync::atomic::Ordering;

use super::early_rule::{Key, GATE};
use super::release::ReleaseError;
use super::release_record::record;
use super::restore_rule::{each_restored, load, RESTORED};
use super::restore_say::{key_failed, refused, restored_none, unchecked};
use super::sealed::{app_ok, seal, GENERATION, SEALED_LEN};
use super::sealed_rule::{after_restore, BODY_LEN};
use super::table::TABLE;
use crate::security::local_build::rules::LOCAL_CEILING;
use crate::security::tpm::error::TpmError;
use crate::security::tpm::machine_key::KeyError;
use crate::security::{log_security_event, AuditSeverity};

/// What the keyring hands in at op 14.
pub enum Given {
    /// No file on the disk.
    None,
    /// Bytes of another length than a sealed list.
    Misshapen,
    List([u8; SEALED_LEN]),
}

/// Enrol again every release root the list keeps, all or none; how many.
/// The first call of the boot settles the gate on what it found of the
/// seal key, whatever else it decides.
pub fn restore_list(given: Given) -> Result<usize, ReleaseError> {
    if !GATE.first() {
        return Err(ReleaseError::Again);
    }
    let (got, key) = restore(given);
    GATE.settle(key);
    got
}

/// No file restores nothing and is recorded. A list no TPM answered for
/// restores nothing and seals nothing this boot: the driver answers "no
/// TPM" for a part that is there and fails too. A TPM that could not
/// derive the key restores nothing and is recorded as a failure. Either
/// way the file stays as it is, never sealed over this boot.
fn restore(given: Given) -> (Result<usize, ReleaseError>, Key) {
    let list = match given {
        Given::None => return (Ok(restored_none("no saved list")), Key::Unasked),
        Given::Misshapen => {
            return (refused("its length is not that of a kept list"), Key::Unasked)
        }
        Given::List(l) => l,
    };
    let want = match seal(&list[..BODY_LEN]) {
        Ok(want) => want,
        Err(KeyError::Tpm(TpmError::NotPresent)) => return (Ok(unchecked()), Key::Unchecked),
        Err(e) => return (key_failed(e.as_str()), Key::Failed),
    };
    (restore_checked(&list, &want), Key::Held)
}

/// The list loaded by the rule, its generation lifted before the table
/// lock is let go, so no seal takes one below it (seal_order.rs).
fn restore_checked(list: &[u8; SEALED_LEN], want: &[u8; 32]) -> Result<usize, ReleaseError> {
    let mut table = TABLE.lock();
    let kept = match load(&mut table, list, want, LOCAL_CEILING, app_ok) {
        Ok(kept) => kept,
        Err(why) => return refused(why),
    };
    let _ = GENERATION.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |g| {
        Some(after_restore(g, kept.generation))
    });
    drop(table);
    crate::security::admission_cache::forget_all();
    each_restored(&kept, |app, release, root, caps| {
        record(app, release, root, caps, RESTORED, None)
    });
    let line = alloc::format!(
        "kept release roots restored: generation {}, {} roots",
        kept.generation,
        kept.n
    );
    log_security_event("dev_roots.release", AuditSeverity::Info, line, None, None, None);
    Ok(kept.n)
}
