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

//! The one place this module talks to the TPM.
//!
//! Every command in the derivation goes through here, which is what makes the
//! safety argument checkable: it is one `unsafe` block with one claim to
//! verify, rather than six call sites each making it separately.

use alloc::vec::Vec;
use core::ops::Deref;

use super::error::KeyError;
use crate::security::hardening::memory_sanitization::secure_zero_slice;
use crate::security::tpm::transact_resending;

/// Longer than any response this module can provoke. The largest is the
/// create, whose public area and private blob together stay well inside this;
/// `transact` refuses to overrun the buffer rather than truncating into it.
const RESPONSE_MAX: usize = 1024;

/// A TPM response that wipes itself when dropped. For the HMAC it is the
/// root key, so the bytes do not stay in freed memory after parsing.
pub(in crate::security::tpm) struct Response(Vec<u8>);

impl Deref for Response {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.0
    }
}

impl Drop for Response {
    fn drop(&mut self) {
        secure_zero_slice(&mut self.0);
    }
}

pub(in crate::security::tpm) fn run(cmd: &[u8]) -> Result<Response, KeyError> {
    let mut buf = [0u8; RESPONSE_MAX];
    /*
     * SAFETY: eKisNonos <ekisanon@proton.me> - every command built under security::tpm
     * creates or flushes a transient object, starts a session, signs, hashes,
     * or reads: PCRs, the rollback counter, and the EK certificate indices
     * 0x01C00002 and 0x01C0000A; or extends PCR 14, which the next reset
     * clears. None writes NV storage or makes an object persistent, so a
     * failure here cannot leave the TPM in a state that outlives the boot.
     * Three commands are the exception, all sent by the SEAL of MkTpmOwner once
     * per machine (owner/seal.rs): SetPrimaryPolicy on the owner, then
     * HierarchyChangeAuth on the owner and on the lockout. Each changes the
     * TPM for good by design, and SEAL reports exactly which of them ran.
     */
    let len = unsafe { transact_resending(cmd, &mut buf) };
    let response = len.map(|n| Response(buf[..n].to_vec())).map_err(KeyError::from);
    secure_zero_slice(&mut buf);
    response
}
