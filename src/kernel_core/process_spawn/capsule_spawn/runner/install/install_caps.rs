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

//! `install_caps`, the cap install of every spawn: applies the workbench rule and
//! boot profile to caps and envelope, records the grant bound and declared
//! caps, marks withheld debug, and refuses spawns in a stopped workbench.

use super::super::super::spec::SpawnError;
use crate::process::caps as proc_caps;
use crate::security::workbench::registry;
use crate::security::workbench::rule::caps::spawn_word;
use crate::security::workbench::rule::record::admits_members;

pub(super) fn install_caps(pid: u32, caps_bits: u64, envelope: u64) -> Result<(), SpawnError> {
    /*
     * Every spawn path installs its caps here; the boot profile trims them.
     * First the workbench rule: the workbench bit is struck from every role
     * (no capsule holds the workbench role yet), and a member is cut to the
     * ceiling and the grants of its workbench. The envelope is cut the same way,
     * so no later grant hands a member back what the cut took.
     */
    let member = member_grants(pid)?;
    let caps_bits = spawn_word(false, caps_bits, member);
    let envelope = spawn_word(false, envelope, member);
    let caps = super::super::profile_gate::caps(caps_bits);
    proc_caps::install_spawn(pid, caps).ok_or(SpawnError::ProcessCreation)?;
    /*
     * The grant bound, trimmed by the same profile so no grant hands back a
     * bit this boot withheld; the installed word is inside it by construction.
     */
    let bound = super::super::profile_gate::caps(envelope) | caps;
    crate::process::caps_envelope::record(pid, bound).ok_or(SpawnError::ProcessCreation)?;
    // Untrimmed: what the manifest declares, the line a call may not cross.
    crate::process::caps::declare(pid, envelope).ok_or(SpawnError::ProcessCreation)?;
    // Said in the process table, so a withheld bit never reads as a manifest change.
    if super::super::profile_gate::withholds_debug(caps_bits) {
        proc_caps::mark_debug_withheld(pid);
    }
    Ok(())
}

/*
 * The grants of the workbench the process is in, or None outside one. A
 * label naming a workbench the registry no longer holds, or one revoked or
 * paused, refuses the spawn: nothing new runs in a stopped workbench.
 */
fn member_grants(pid: u32) -> Result<Option<u64>, SpawnError> {
    let Some(id) = crate::process::core::workbench_of(pid) else {
        return Ok(None);
    };
    match registry::record(id) {
        Some(r) if admits_members(&r) => Ok(Some(r.grants)),
        _ => Err(SpawnError::WorkbenchStopped),
    }
}
