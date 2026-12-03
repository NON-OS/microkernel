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

//! MkTpmOwner's SEAL, after the caller's checks (the installer, on a live
//! boot; syscall/microkernel/tpm_owner.rs). In order, each refused with its
//! own reason before anything changes:
//!
//! 3. ownerAuth and lockoutAuth are both clear, or only the lockout is,
//!    after a seal stopped between the two (`finish_lockout`);
//! 4. the protected floor pair exists and is the loader's, on the TPM's own
//!    answer (state.rs);
//! 5. the person agreed;
//! 6. the TPM implements TPM2_SetPrimaryPolicy.
//!
//! Then, each step only after the last succeeded and none retried:
//! SetPrimaryPolicy(owner) to PolicyCommandCode(CreatePrimary); one probe key
//! derived through the empty password and again through that policy, which
//! must be the same bytes, or SEAL stops with the TPM still unsealed; the
//! owner's authValue; the lockout's. Each new authValue is 32 bytes from the
//! kernel's RNG, sent once and wiped, so nobody holds it afterwards. What a
//! failure leaves is reported as the steps done.

use super::hierarchy::{
    build_change_auth, build_set_primary_policy, send, TPM_CC_SET_PRIMARY_POLICY, TPM_RH_LOCKOUT, TPM_RH_OWNER,
};
use super::state::state;
use super::supported::implements;
use crate::crypto::rng::fill_random_bytes_secure;
use crate::security::hardening::memory_sanitization::secure_zero_slice;
use crate::security::tpm::machine_key::derive::derive_as;
use crate::security::tpm::machine_key::primary::{owner_policy, OwnerAuth};
use crate::security::tpm::machine_key::KeyError;

/// The label of the probe key, used for nothing else.
const PROBE_LABEL: &[u8] = b"tpm/owner/seal-probe";

/// The steps done, as the state word reports them.
pub const POLICY_SET: u64 = 1 << 0;
pub const PROBE_AGREED: u64 = 1 << 1;
pub const OWNER_SEALED: u64 = 1 << 2;
pub const LOCKOUT_SEALED: u64 = 1 << 3;
pub const SEALED: u64 = POLICY_SET | PROBE_AGREED | OWNER_SEALED | LOCKOUT_SEALED;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SealError {
    /// Condition 3: an authorisation is already set. Nothing is sent.
    AlreadySealed,
    /// Condition 4: the pair is missing or is not the loader's.
    PairNotOurs,
    /// Condition 5: the person did not agree.
    NoConsent,
    /// Condition 6: no TPM2_SetPrimaryPolicy.
    Unsupported,
    /// The TPM could not be asked before anything changed.
    Tpm(KeyError),
    /// A step failed; `done` holds the steps before it.
    Failed { done: u64, error: KeyError },
    /// The probe keys differ; the policy is set and nothing is sealed.
    ProbeMismatch,
}

/// Seal the owner and lockout, the person having agreed when `consent`.
pub fn seal(consent: bool) -> Result<(), SealError> {
    seal_with(consent, |how| derive_as(PROBE_LABEL, Some(how)))
}

/// [`seal`] with the probe derivation given, so a test can make the two
/// probes differ.
pub(in crate::security::tpm) fn seal_with(
    consent: bool,
    probe: impl Fn(OwnerAuth) -> Result<[u8; 32], KeyError>,
) -> Result<(), SealError> {
    let now = state().map_err(SealError::Tpm)?;
    match plan(now.owner_auth_set, now.lockout_auth_set, now.pair_ours, consent) {
        Plan::Refuse(e) => return Err(e),
        Plan::FinishLockout => return finish_lockout(&probe),
        Plan::Full => {}
    }
    if !implements(TPM_CC_SET_PRIMARY_POLICY).map_err(SealError::Tpm)? {
        return Err(SealError::Unsupported);
    }
    let fail = |done: u64| move |error: KeyError| SealError::Failed { done, error };

    send(build_set_primary_policy(TPM_RH_OWNER, &owner_policy())).map_err(fail(0))?;
    let mut by_password = probe(OwnerAuth::Password).map_err(fail(POLICY_SET))?;
    let mut by_policy = probe(OwnerAuth::Policy).map_err(fail(POLICY_SET))?;
    let agreed = by_password == by_policy;
    secure_zero_slice(&mut by_password);
    secure_zero_slice(&mut by_policy);
    if !agreed {
        return Err(SealError::ProbeMismatch);
    }
    let done = POLICY_SET | PROBE_AGREED;
    seal_one(TPM_RH_OWNER).map_err(fail(done))?;
    seal_one(TPM_RH_LOCKOUT).map_err(fail(done | OWNER_SEALED))?;
    Ok(())
}

/*
 * A seal that set the owner's authValue and stopped before the lockout's
 * (the TPM or the RNG failing on the last step) left the lockout on the
 * empty password: anything that can send TPM commands, another system booted
 * from a stick among them, could then TPM2_Clear the owner hierarchy and the
 * floor pair with it. Every later SEAL saw the owner set and stopped at
 * condition 3, so nothing could finish the step. It is finished here, on the
 * same conditions as a whole seal, and only where the owner was sealed by
 * this sequence: a key derived through the owner policy this seal installs
 * must come out, which an owner someone else set, by password alone, does
 * not give.
 *
 * Residual, stated: the probe proves the owner's primary policy is this
 * sequence's, not who set the owner's password. owner_policy() is public
 * (PolicyCommandCode(CreatePrimary)), so whoever set ownerAuth could have
 * installed the same policy and passes. The finish then seals only that
 * TPM's lockout, with bytes nobody keeps, on the person's consent: it takes
 * authority away from everyone and gives none to anyone.
 *
 * LOCKOUT_SEALED, which TCB's static gate lists as declared and not
 * enforced, is a bit of the state word SEAL reports, not a check.
 */
fn finish_lockout(probe: &impl Fn(OwnerAuth) -> Result<[u8; 32], KeyError>) -> Result<(), SealError> {
    let mut by_policy = probe(OwnerAuth::Policy).map_err(|_| SealError::AlreadySealed)?;
    secure_zero_slice(&mut by_policy);
    seal_one(TPM_RH_LOCKOUT).map_err(|error| SealError::Failed { done: POLICY_SET | PROBE_AGREED | OWNER_SEALED, error })
}

/// What SEAL does from the TPM's state and the person's answer, decided
/// before any command is sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plan {
    /// Nothing is sent.
    Refuse(SealError),
    /// Policy, probe, owner, lockout: a whole seal.
    Full,
    /// The probe through the owner policy, then the lockout alone.
    FinishLockout,
}

/// Pure, so it is proved apart from the TPM: a set lockout refuses before
/// anything else (condition 3); the pair and consent gate both seals; and an
/// owner already set is never sealed again, since only `Full` changes the
/// owner's authValue and `Full` needs it clear.
pub const fn plan(owner_set: bool, lockout_set: bool, pair_ours: bool, consent: bool) -> Plan {
    if lockout_set {
        return Plan::Refuse(SealError::AlreadySealed);
    }
    if !pair_ours {
        return Plan::Refuse(SealError::PairNotOurs);
    }
    if !consent {
        return Plan::Refuse(SealError::NoConsent);
    }
    if owner_set {
        Plan::FinishLockout
    } else {
        Plan::Full
    }
}

/// The hierarchy's authValue set to fresh random bytes nobody keeps.
fn seal_one(hierarchy: u32) -> Result<(), KeyError> {
    let mut secret = [0u8; 32];
    let drawn = fill_random_bytes_secure(&mut secret).map_err(|_| KeyError::NoRandomness);
    let sent = drawn.and_then(|()| send(build_change_auth(hierarchy, &secret)));
    secure_zero_slice(&mut secret);
    sent
}
