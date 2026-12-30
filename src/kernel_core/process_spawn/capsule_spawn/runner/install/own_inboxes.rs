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

//! The inboxes a capsule owns from its first moment (own_names.rs):
//! `proc.<pid>`, where its requests arrive, `stdin.<pid>`, what its parent
//! feeds it, and `stdout.<pid>`, what it prints, for its parent to drain,
//! when a process launched it; and `stderr.<pid>` for a child whose parent
//! pipes its stderr apart.

extern crate alloc;

use super::super::super::spec::SpawnError;
use crate::ipc::nonos_inbox::answers_name::{answers, ANSWERS_CAPACITY};
use crate::ipc::nonos_inbox::{self, own_names};
use crate::process::stdio_route::{has_reader, ErrRoute, Routes};

/// Messages a capsule's stdin inbox holds before its parent is told EBUSY.
const STDIN_CAPACITY: usize = 64;

pub(super) fn register(pid: u32, stdio: Routes) -> Result<(), SpawnError> {
    nonos_inbox::register_inbox(&own_names::requests(pid), pid)
        .map_err(|_| SpawnError::ProcessCreation)?;
    /*
     * Only where a process launched it, so a parent may drain it: what a
     * child of the kernel prints goes to serial alone, never held in an
     * inbox that fills once and stays full for the whole boot.
     */
    if has_reader(crate::process::get_parent_pid(pid)) {
        nonos_inbox::register_inbox(&own_names::stdout(pid), pid)
            .map_err(|_| SpawnError::ProcessCreation)?;
    }
    /*
     * Only where something reads it: any other stderr goes by a route that
     * ends in some process's stdout, a parent's stderr pipe, or nowhere.
     */
    if stdio.stderr == ErrRoute::Pipe {
        nonos_inbox::register_inbox(&own_names::stderr(pid), pid)
            .map_err(|_| SpawnError::ProcessCreation)?;
    }
    /*
     * What its parent feeds it (MkProcInput), drained with MkStdinRead. It
     * goes with `proc.<pid>` when the process is torn down. Small: every
     * capsule has one, and a parent refused by a full one feeds it later.
     */
    nonos_inbox::register_inbox_with_capacity(&own_names::stdin(pid), pid, STDIN_CAPACITY)
        .map_err(|_| SpawnError::ProcessCreation)
}

/// `answers.<pid>`, for a capsule spawned with a reply inbox: its own calls
/// are answered there (ipc/reply_inbox.rs).
pub(super) fn register_answers(pid: u32) -> Result<(), SpawnError> {
    nonos_inbox::register_inbox_with_capacity(&answers(pid), pid, ANSWERS_CAPACITY)
        .map_err(|_| SpawnError::ProcessCreation)
}
