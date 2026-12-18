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

//! The creation of an admitted copy (capsule_spawn::admitted_copies).

use super::super::types::{Pid, Priority, ProcessState};
use super::create::create_flagged;
use crate::kernel_core::process_spawn::capsule_spawn::AttestedParent;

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
    create_flagged(name, state, prio, mem_kb, parent_override, mark)
}
