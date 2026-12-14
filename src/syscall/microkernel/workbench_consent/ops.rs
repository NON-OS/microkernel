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

//! The operations of MkWorkbenchConsent and the call itself: the caller
//! check first, then one widening asked, applied or withdrawn.

use super::super::errnos::{ERRNO_INVAL, ERRNO_PERM};
use super::enrol::{apply_enrol, ask_enrol};
use super::errno::{asked, errno};
use super::host::host_named;
use super::publish::{apply_publish, ask_publish};
use super::roots::{read_sealed, remove_root, restore_roots};
use crate::security::workbench::ask::{self, Widening};
use crate::security::workbench::rule::host::MAX_HOST;

pub const ASK_CREATE: u64 = 1;
pub const ASK_GRANT: u64 = 2;
pub const ASK_ALLOW: u64 = 3;
pub const ASK_CRED: u64 = 4;
pub const APPLY: u64 = 5;
pub const WITHDRAW: u64 = 6;
pub const ASK_PUBLISH: u64 = 7;
pub const APPLY_PUBLISH: u64 = 8;
pub const WITHDRAW_PUBLISH: u64 = 9;
pub const ASK_ENROL: u64 = 10;
pub const APPLY_ENROL: u64 = 11;
pub const WITHDRAW_ENROL: u64 = 12;
pub const REMOVE_ROOT: u64 = 13;
pub const RESTORE_ROOTS: u64 = 14;
pub const READ_SEALED: u64 = 15;
/// A publish quote of a receipt (ADR 0003), on a development kernel alone.
pub const QUOTE_PUBLISH: u64 = 16;

/// The one endpoint whose owner may make `op`: the keyring for a release
/// for the kept list of release roots and for a publish quote, the store for a release root
/// from another machine, Settings for removing one, the desktop shell for
/// the rest.
pub const fn caller_for(op: u64) -> &'static str {
    match op {
        ASK_PUBLISH | APPLY_PUBLISH | WITHDRAW_PUBLISH => "keyring",
        RESTORE_ROOTS | READ_SEALED => "keyring",
        #[cfg(feature = "nonos-dev-attest")]
        QUOTE_PUBLISH => "keyring",
        ASK_ENROL | APPLY_ENROL | WITHDRAW_ENROL => "app.store",
        REMOVE_ROOT => "app.settings",
        _ => "desktop_shell",
    }
}

pub fn sys_workbench_consent(op: u64, a: u64, b: u64, c: u64) -> i64 {
    if !crate::services::registry::caller_owns(caller_for(op)) {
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
        ASK_PUBLISH => ask_publish(asker, a, b, c),
        APPLY_PUBLISH => apply_publish(asker, a, b),
        ASK_ENROL => ask_enrol(asker, a, b, c),
        APPLY_ENROL => apply_enrol(asker, a, b),
        REMOVE_ROOT => remove_root(asker, a, b),
        RESTORE_ROOTS => restore_roots(a, b),
        READ_SEALED => read_sealed(a, b),
        #[cfg(feature = "nonos-dev-attest")]
        QUOTE_PUBLISH => super::quote::quote_publish(asker, a, b, c),
        WITHDRAW | WITHDRAW_PUBLISH | WITHDRAW_ENROL => match ask::withdraw(asker, a) {
            Ok(()) => 0,
            Err(e) => errno(e),
        },
        _ => ERRNO_INVAL,
    }
}
