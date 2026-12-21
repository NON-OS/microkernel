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

//! The creations of a capsule spawn: a process marked installing, and an
//! admitted copy (`capsule_spawn::admitted_copies`).

use super::super::types::{Pid, Priority, ProcessState};
use super::create::create_flagged;
use super::enter::Refused;
use crate::kernel_core::process_spawn::capsule_spawn::AttestedParent;

/// `create_process_with_parent` for a capsule spawn: the process
/// enters the table already marked as installing, so a kill that reaches it
/// before the spawn lets it go cannot free its pid (`core/installing.rs`).
/// Gives the pid and the parent it entered under; a finalize may set 1 after.
pub(crate) fn create_installing(
    name: &str,
    state: ProcessState,
    prio: Priority,
    mem_kb: u64,
    parent_override: Option<AttestedParent>,
) -> Result<(Pid, Pid), Refused> {
    let mark = super::super::installing::INSTALLING;
    create_flagged(name, state, prio, mem_kb, parent_override, mark)
}

/// `create_installing` for an admitted copy: marked a copy before it is
/// visible in the table, the only process that may carry the `copy.` label.
pub(crate) fn create_installing_copy(
    name: &str,
    state: ProcessState,
    prio: Priority,
    mem_kb: u64,
    parent_override: Option<AttestedParent>,
) -> Result<(Pid, Pid), &'static str> {
    let mark = super::super::installing::INSTALLING | super::super::copy_mark::COPY;
    create_flagged(name, state, prio, mem_kb, parent_override, mark).map_err(Refused::why)
}
