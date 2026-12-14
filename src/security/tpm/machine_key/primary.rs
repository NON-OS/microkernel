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

//! How the owner hierarchy authorises `TPM2_CreatePrimary`, which every key
//! here comes out of. Until MkTpmOwner seals the owner (NKA-2026-006) its
//! authorisation is the empty password. SEAL first sets the hierarchy's
//! authPolicy to [`owner_policy`], PolicyCommandCode(CreatePrimary) and
//! nothing else, so afterwards the primary is created through a policy
//! session that reaches that digest, and the same seed and template give the
//! same key as before. No other owner command is opened by it. Which way is
//! taken follows TPMA_PERMANENT.ownerAuthSet.

use alloc::vec::Vec;

use super::consts::{NONCE_LEN, TPM_CC_CREATE_PRIMARY, TPM_ST_NO_SESSIONS};
use super::create::{build_create, parse_create};
use super::error::KeyError;
use super::flush::build_flush;
use super::run::run;
use super::session::{build_start, parse_start};
use super::wire::{checked, frame};
use crate::crypto::hash::sha256;
use crate::crypto::rng::fill_random_bytes_secure;
use crate::security::tpm::owner::owner_auth_set;

const TPM_CC_POLICY_COMMAND_CODE: u32 = 0x0000_016C;
/// The password session, presenting the hierarchy's empty authValue.
const TPM_RS_PW: u32 = 0x4000_0009;

/// How the owner hierarchy is authorised for one CreatePrimary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::security::tpm) enum OwnerAuth {
    /// The empty owner password: an owner not sealed.
    Password,
    /// A policy session reaching [`owner_policy`]: an owner sealed.
    Policy,
}

/// `H(0^32 || TPM_CC_PolicyCommandCode || TPM_CC_CreatePrimary)`: the owner
/// hierarchy's authPolicy once sealed.
pub(in crate::security::tpm) fn owner_policy() -> [u8; 32] {
    let mut m = Vec::with_capacity(40);
    m.extend_from_slice(&[0u8; 32]);
    m.extend_from_slice(&TPM_CC_POLICY_COMMAND_CODE.to_be_bytes());
    m.extend_from_slice(&TPM_CC_CREATE_PRIMARY.to_be_bytes());
    sha256(&m)
}

/// The way this TPM's owner is authorised now.
pub(in crate::security::tpm) fn current() -> Result<OwnerAuth, KeyError> {
    Ok(if owner_auth_set()? { OwnerAuth::Policy } else { OwnerAuth::Password })
}

fn build_policy_command_code(session: u32, cc: u32) -> Vec<u8> {
    let mut body = Vec::with_capacity(8);
    body.extend_from_slice(&session.to_be_bytes());
    body.extend_from_slice(&cc.to_be_bytes());
    frame(TPM_ST_NO_SESSIONS, TPM_CC_POLICY_COMMAND_CODE, &body)
}

/// The primary whose template carries `policy`, the owner authorised `how`;
/// its handle.
pub(in crate::security::tpm) fn create_primary(
    policy: &[u8; 32],
    how: OwnerAuth,
) -> Result<u32, KeyError> {
    create_with(how, |auth| build_create(policy, auth), parse_create)
}

/// One `TPM2_CreatePrimary` under the owner, authorised `how`: `build` makes
/// the command for the authorisation handle it is given, `parse` reads the
/// answer. The publish key of ADR 0003 comes out of the same door.
pub(in crate::security::tpm) fn create_with<T>(
    how: OwnerAuth,
    build: impl Fn(u32) -> Vec<u8>,
    parse: impl Fn(&[u8]) -> Result<T, KeyError>,
) -> Result<T, KeyError> {
    match how {
        OwnerAuth::Password => parse(&run(&build(TPM_RS_PW))?),
        OwnerAuth::Policy => {
            let mut nonce = [0u8; NONCE_LEN];
            fill_random_bytes_secure(&mut nonce).map_err(|_| KeyError::NoRandomness)?;
            let session = parse_start(&run(&build_start(&nonce))?)?;
            let made = checked(&run(&build_policy_command_code(session, TPM_CC_CREATE_PRIMARY))?)
                .map(|_| ())
                .and_then(|()| parse(&run(&build(session))?));
            /* continueSession is clear, so a create that succeeded ended the
             * session; any other path gives it back here. */
            if made.is_err() {
                let _ = run(&build_flush(session));
            }
            made
        }
    }
}
