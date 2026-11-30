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

//! MkWorkbenchOf: what the keyring needs to release a forge credential.
//!
//! The keyring holds forge tokens sealed to a workbench's identity and
//! releases one to a member only for a host the person granted that
//! workbench. It asks here, for the process that sent it a request: the
//! workbench's id, its identity (ids restart every boot, identities do not
//! repeat), and whether the named host is granted. Only the keyring may ask,
//! since an identity is what a sealed entry is bound to. The keyring is
//! identified by owning the `keyring` endpoint: that name is reserved
//! (services/registry/reserved.rs) and baked to the vendor's keyring capsule,
//! so no other capsule can hold it.
//!
//! The answer is a snapshot. The keyring asks and then releases in the same
//! request, so a revoke landing between the two lets that one token go; a
//! released token cannot be recalled in any case. From the revoke on, every
//! answer reports no grant.

use super::errnos::{ERRNO_FAULT, ERRNO_INVAL, ERRNO_PERM};
use crate::security::workbench::rule::host::{normal_host, MAX_HOST};

/// id u64 LE, identity 16 bytes, granted u8.
pub const REPLY_LEN: usize = 25;

pub fn sys_workbench_of(pid: u64, host_ptr: u64, host_len: u64, out_ptr: u64) -> i64 {
    if !crate::services::registry::caller_owns("keyring") {
        return ERRNO_PERM;
    }
    let Ok(pid) = u32::try_from(pid) else {
        return ERRNO_INVAL;
    };
    if pid == 0 || out_ptr == 0 || host_len > MAX_HOST as u64 {
        return ERRNO_INVAL;
    }
    let hash = match host_hash(host_ptr, host_len as usize) {
        Ok(h) => h,
        Err(e) => return e,
    };
    let (id, identity, granted) = crate::security::workbench::gate::standing(pid, hash.as_ref());
    let mut reply = [0u8; REPLY_LEN];
    reply[..8].copy_from_slice(&id.to_le_bytes());
    reply[8..24].copy_from_slice(&identity);
    reply[24] = u8::from(granted);
    if crate::usercopy::validate_user_write(out_ptr, REPLY_LEN).is_err()
        || crate::usercopy::copy_to_user(out_ptr, &reply).is_err()
    {
        return ERRNO_FAULT;
    }
    0
}

/* The hash of the normalised host, or None when no host is asked about. */
fn host_hash(ptr: u64, len: usize) -> Result<Option<[u8; 32]>, i64> {
    if len == 0 {
        return Ok(None);
    }
    if ptr == 0 {
        return Err(ERRNO_INVAL);
    }
    let mut raw = [0u8; MAX_HOST];
    if crate::usercopy::validate_user_read(ptr, len).is_err()
        || crate::usercopy::copy_from_user(ptr, &mut raw[..len]).is_err()
    {
        return Err(ERRNO_FAULT);
    }
    let mut host = [0u8; MAX_HOST];
    let n = normal_host(&raw[..len], &mut host).ok_or(ERRNO_INVAL)?;
    Ok(Some(crate::crypto::hash::blake3::blake3_hash(&host[..n])))
}
