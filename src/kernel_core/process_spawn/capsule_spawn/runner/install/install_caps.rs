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

//! `install_caps`, the cap install of every spawn: applies the mask of the
//! install words (ADR 0006, the mask page), then the workbench rule and boot
//! profile, to caps and envelope, records the grant bound and declared caps,
//! marks withheld debug, and refuses spawns in a stopped workbench.

use super::super::super::spec::SpawnError;
use super::super::start::ToolStart;
use crate::process::caps as proc_caps;
use crate::security::local_build::sign_mask::{cleared, words, NAMED};
use crate::security::workbench::registry;
use crate::security::workbench::rule::record::admits_members;
use crate::userspace::sign_holder::LocalSignHolder;

/// What the mask learns of a spawn from its caller, never from a record:
/// the token of its spawn site, borrowed from the start, its tool start,
/// whether its signed namespace is that of a tool and has a tool tree.
pub(super) struct MaskIn<'a> {
    pub holder: Option<&'a LocalSignHolder>,
    pub tool: Option<&'a ToolStart>,
    pub tool_namespace: bool,
    pub tree: bool,
}

pub(super) fn install_caps(
    pid: u32,
    caps_bits: u64,
    envelope: u64,
    mask: &MaskIn<'_>,
) -> Result<u64, SpawnError> {
    /*
     * Every spawn path installs its caps here, and every word comes from
     * `words` alone: the mask first, from both the caps and the envelope, so
     * none of the three words written below holds a cleared bit and no grant
     * inside the bound gives one; then the workbench rule (the workbench bit
     * struck from every role, a member cut to the ceiling and the grants of
     * its workbench); then the boot profile.
     */
    let kind = mask.holder.map(|h| h.kind());
    let by = mask.tool.map(|t| t.started_by);
    let clear = cleared(kind, by, mask.tool_namespace, mask.tree);
    let member = member_grants(pid)?;
    let w = words(clear, caps_bits, envelope, member, super::super::profile_gate::caps);
    proc_caps::install_spawn(pid, w.installed).ok_or(SpawnError::ProcessCreation)?;
    // The grant bound, trimmed by the same profile; the installed word is in it.
    crate::process::caps_envelope::record(pid, w.bound).ok_or(SpawnError::ProcessCreation)?;
    // Untrimmed: what the manifest declares, the line a call may not cross.
    crate::process::caps::declare(pid, w.declared).ok_or(SpawnError::ProcessCreation)?;
    // Said in the process table, so a withheld bit never reads as a manifest change.
    if super::super::profile_gate::withholds_debug(w.caps) {
        proc_caps::mark_debug_withheld(pid);
    }
    // The bits taken, for the caller to say once nothing it does can fail.
    Ok(w.taken)
}

/// One `[CAP-DENY]` line for each bit of `bits` the mask took, written by
/// each caller after its last fallible step, just before the queue.
pub(super) fn deny_lines(pid: u32, bits: u64) {
    for (_, name) in NAMED.iter().filter(|(bit, _)| bits & bit != 0) {
        let line = alloc::format!("[CAP-DENY] install: pid={pid} loses {name}");
        crate::sys::serial::println(line.as_bytes());
    }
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
