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

//! MkWorkbenchConsent(op, a, b, c): the desktop shell asks the person for a
//! workbench widening, and applies it once they have typed back the code.
//!
//! - ASK_CREATE (1): make a workbench.
//! - ASK_GRANT (2, id, grants): grant capabilities.
//! - ASK_ALLOW (3, id, port): let the members reach a port.
//! - ASK_CRED (4, id, host, host_len): a forge credential for a host.
//!
//! Each returns a ticket. The code goes to the screen alone (ask.rs).
//!
//! - APPLY (5, ticket): EINPROGRESS until the person answers, EACCES once
//!   they decline or the answer is wrong, ENOENT once the ask has lapsed,
//!   ESTALE if the workbench was paused or revoked since, and once approved
//!   the widening's result: the new id for ASK_CREATE, 0 for the rest. An
//!   approval lapses ten seconds after the person gives it.
//! - WITHDRAW (6, ticket): takes the ask back.
//!
//! Only the process owning the `desktop_shell` endpoint may call, and a
//! ticket answers only the process that asked for it. Nothing the caller
//! passes at APPLY reaches the registry: the kernel applies what it showed.

use super::errnos::{
    ERRNO_ACCES, ERRNO_AGAIN, ERRNO_BUSY, ERRNO_FAULT, ERRNO_INPROGRESS, ERRNO_INVAL, ERRNO_IO,
    ERRNO_NODEV, ERRNO_NOENT, ERRNO_NOSPC, ERRNO_PERM, ERRNO_STALE,
};
use crate::security::workbench::ask::{self, AskError, Widening};
use crate::security::workbench::registry::RegistryError;
use crate::security::workbench::rule::host::{normal_host, MAX_HOST};

pub const ASK_CREATE: u64 = 1;
pub const ASK_GRANT: u64 = 2;
pub const ASK_ALLOW: u64 = 3;
pub const ASK_CRED: u64 = 4;
pub const APPLY: u64 = 5;
pub const WITHDRAW: u64 = 6;

pub fn sys_workbench_consent(op: u64, a: u64, b: u64, c: u64) -> i64 {
    if !crate::services::registry::caller_owns("desktop_shell") {
        return ERRNO_PERM;
    }
    let Some(asker) = crate::process::current_process_id() else {
        return ERRNO_PERM;
    };
    match op {
        ASK_CREATE => asked(ask::ask(asker, Widening::Create, &[])),
        ASK_GRANT => asked(ask::ask(asker, Widening::Grant { id: a, grants: b }, &[])),
        ASK_ALLOW => match u32::try_from(b) {
            Ok(port) => asked(ask::ask(asker, Widening::Allow { id: a, port }, &[])),
            Err(_) => ERRNO_INVAL,
        },
        ASK_CRED => {
            let mut host = [0u8; MAX_HOST];
            let n = match host_named(b, c, &mut host) {
                Ok(n) => n,
                Err(e) => return e,
            };
            let hash = crate::crypto::hash::blake3::blake3_hash(&host[..n]);
            asked(ask::ask(asker, Widening::Cred { id: a, host: hash }, &host[..n]))
        }
        APPLY => match ask::apply(asker, a) {
            Ok(v) => v as i64,
            Err(e) => errno(e),
        },
        WITHDRAW => match ask::withdraw(asker, a) {
            Ok(()) => 0,
            Err(e) => errno(e),
        },
        _ => ERRNO_INVAL,
    }
}

fn asked(r: Result<u64, AskError>) -> i64 {
    match r {
        Ok(ticket) => ticket as i64,
        Err(e) => errno(e),
    }
}

fn errno(e: AskError) -> i64 {
    match e {
        AskError::Busy => ERRNO_BUSY,
        AskError::Wait => ERRNO_AGAIN,
        AskError::NoTrustedDisplay => ERRNO_NODEV,
        AskError::NoEntropy => ERRNO_IO,
        AskError::Refused => ERRNO_INVAL,
        AskError::Unknown => ERRNO_NOENT,
        AskError::Pending => ERRNO_INPROGRESS,
        AskError::Declined => ERRNO_ACCES,
        AskError::Failed(RegistryError::Unknown) => ERRNO_NOENT,
        AskError::Failed(RegistryError::Exhausted) => ERRNO_NOSPC,
        AskError::Failed(RegistryError::NoEntropy) => ERRNO_IO,
        AskError::Failed(RegistryError::Stale) => ERRNO_STALE,
        AskError::Failed(RegistryError::Refused(_)) => ERRNO_INVAL,
    }
}

/// The host named at `ptr`, normalised into `out` (rule::host); its length.
fn host_named(ptr: u64, len: u64, out: &mut [u8; MAX_HOST]) -> Result<usize, i64> {
    if ptr == 0 || len == 0 || len > MAX_HOST as u64 {
        return Err(ERRNO_INVAL);
    }
    let len = len as usize;
    let mut raw = [0u8; MAX_HOST];
    if crate::usercopy::validate_user_read(ptr, len).is_err()
        || crate::usercopy::copy_from_user(ptr, &mut raw[..len]).is_err()
    {
        return Err(ERRNO_FAULT);
    }
    normal_host(&raw[..len], out).ok_or(ERRNO_INVAL)
}
