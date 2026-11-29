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

//! Whether a dying process still owns its reply endpoint, decided on the
//! endpoint list itself. The reply endpoint and its inbox are found by name,
//! and the name is the capsule's, not the process's: a relaunch under the
//! same name registers them again. A release by name alone therefore took a
//! successor's reply endpoint and inbox when the dying process's release ran
//! after the relaunch, which it does: once at the exit and again when the
//! tables are freed a tick or more later (process/exit/finalize.rs). Every
//! call the successor then made failed ENOENT on its receive (ledger H-19).
//!
//! The endpoint carries the owning pid once the spawn has adopted it
//! (adopt.rs), so it is the one record of whose the name is. A pure function
//! of the list, so kernel_proofs runs it on the host (reply_owner).

extern crate alloc;

use alloc::vec::Vec;

use super::endpoint::ServiceEndpoint;

/// Remove the endpoint named `name` if, and only if, `pid` owns it, and say
/// whether it did. An endpoint under another pid, or none at all, is left as
/// it is: the name is someone else's now, or already released. Pid 0 is the
/// spawn that registered the name and has not adopted it yet.
pub(crate) fn take_if_owned(eps: &mut Vec<ServiceEndpoint>, name: &str, pid: u32) -> bool {
    let mut i = 0;
    while i < eps.len() {
        if eps[i].name == name {
            if eps[i].pid == pid {
                eps.remove(i);
                return true;
            }
            return false;
        }
        i += 1;
    }
    false
}
