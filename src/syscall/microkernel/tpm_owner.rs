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

//! `MkTpmOwner(op, consent, state_ptr)`: the TPM's owner and lockout
//! authorisations (NKA-2026-006, step 1). Interim: the call is deleted once
//! the TPM service exists (step 3 of the migration).
//!
//! STATE (`op` 0) needs no capability and returns the state word: bit 0
//! ownerAuthSet, bit 1 lockoutAuthSet, bit 2 the protected floor pair exists
//! and passes the name check.
//!
//! SEAL (`op` 1) sets both authorisations to values nobody keeps, once. It is
//! refused, in this order and each with its own errno, unless:
//!
//! 1. the caller is system tier and is one of the kernel's own disk
//!    installers, by pid and by measurement (EACCES);
//! 2. this is a live boot (EPERM);
//! 3. neither authorisation is set (EALREADY; nothing is sent). An owner
//!    sealed by an earlier SEAL that stopped before the lockout is the one
//!    exception: the lockout alone is sealed then, once a key derived
//!    through the owner policy shows the owner is this sequence's;
//! 4. the pair exists and is the loader's (ENOENT);
//! 5. `consent` is [`CONSENT`], passed only after the person said yes to the
//!    installer's question (EINVAL);
//! 6. the TPM implements TPM2_SetPrimaryPolicy (ENOTSUP).
//!
//! When a step then fails, or the probe keys differ, SEAL returns EIO. When
//! `state_ptr` is not 0 SEAL writes the steps done there, whatever the
//! outcome (security::tpm::owner: POLICY_SET, PROBE_AGREED, OWNER_SEALED,
//! LOCKOUT_SEALED). No step is retried.

use crate::security::tpm::machine_key::KeyError;
use crate::security::tpm::owner::{seal, state, SealError, SEALED};
use crate::syscall::microkernel::errnos::{
    ERRNO_ACCES, ERRNO_ALREADY, ERRNO_FAULT, ERRNO_INVAL, ERRNO_IO, ERRNO_NODEV, ERRNO_NOENT, ERRNO_NOTSUP,
    ERRNO_PERM, ERRNO_RANGE,
};
use crate::usercopy::copy_to_user;

const STATE: u64 = 0;
const SEAL: u64 = 1;

/// The consent flag: `NONOSEAL` in ASCII. Any other value is no consent, so
/// a code path that never asked cannot reach the seal by passing a boolean.
pub const CONSENT: u64 = 0x4E4F_4E4F_5345_414C;

fn tpm_errno(e: KeyError) -> i64 {
    match e {
        KeyError::Tpm(_) => ERRNO_NODEV,
        _ => ERRNO_IO,
    }
}

pub fn sys_tpm_owner(op: u64, consent: u64, state_ptr: u64) -> i64 {
    match op {
        STATE => state().map_or_else(tpm_errno, |s| s.word() as i64),
        SEAL => seal_call(consent, state_ptr),
        _ => ERRNO_RANGE,
    }
}

/// The caller's installer measurement, when the caller may seal.
fn installer() -> Option<[u8; 32]> {
    let pid = crate::process::current_pid()?;
    if !crate::process::core::spawn_tier::is_system(pid) {
        return None;
    }
    crate::userspace::capsule_install::installer_measurement(pid)
}

fn seal_call(consent: u64, state_ptr: u64) -> i64 {
    let Some(by) = installer() else {
        return ERRNO_ACCES;
    };
    if !crate::fs::blockfs_volume::live() {
        return ERRNO_PERM;
    }
    let outcome = seal(consent == CONSENT);
    let done = match outcome {
        Ok(()) => SEALED,
        Err(SealError::Failed { done, .. }) => done,
        Err(SealError::ProbeMismatch) => crate::security::tpm::owner::POLICY_SET,
        Err(_) => 0,
    };
    if state_ptr != 0 && copy_to_user(state_ptr, &done.to_le_bytes()).is_err() {
        return ERRNO_FAULT;
    }
    match outcome {
        Ok(()) => {
            crate::log::info!(
                "tpm: owner and lockout sealed by {:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
                by[0], by[1], by[2], by[3], by[4], by[5], by[6], by[7]
            );
            0
        }
        Err(SealError::AlreadySealed) => ERRNO_ALREADY,
        Err(SealError::PairNotOurs) => ERRNO_NOENT,
        Err(SealError::NoConsent) => ERRNO_INVAL,
        Err(SealError::Unsupported) => ERRNO_NOTSUP,
        Err(SealError::Tpm(e)) => tpm_errno(e),
        Err(SealError::Failed { done, error }) => {
            crate::log::warn!("tpm: seal stopped, steps done {:#x}: {:?}", done, error);
            ERRNO_IO
        }
        Err(SealError::ProbeMismatch) => {
            crate::log::warn!("tpm: seal stopped, the probe keys differ; owner and lockout not sealed");
            ERRNO_IO
        }
    }
}
