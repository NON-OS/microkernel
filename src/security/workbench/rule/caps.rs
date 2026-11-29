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

//! What a workbench member may hold.
//!
//! The bits are written out rather than taken from `Capability` so the file
//! has no kernel dependency: a host proof and the extraction include it whole.
//! `security::workbench` asserts at compile time that each equals the
//! kernel's own bit, so the two cannot drift.

pub const CORE_EXEC: u64 = 1 << 0;
pub const IPC: u64 = 1 << 3;
pub const MEMORY: u64 = 1 << 4;
pub const FOREIGN_EXEC: u64 = 1 << 32;
pub const WORKBENCH: u64 = 1 << 45;

/// The workbench personality's word, and the most any member holds before
/// grants (`WB_CEILING`): a native tool launched in gets no more than the
/// personality does.
pub const WB_ROLE_CAPS: u64 = CORE_EXEC | IPC | MEMORY | FOREIGN_EXEC | WORKBENCH;
pub const WB_CEILING: u64 = WB_ROLE_CAPS;

/// The bits a grant may carry. A network grant is a record `net.sockets`
/// checks, not a capability bit, so no capability bit is grantable today.
/// Widening this is one visible edit, and the proofs re-check it.
pub const GRANTABLE: u64 = 0;

/// The word a process installs with, before any member cut: the workbench
/// role's own word, or what was asked with the workbench bit struck, so no
/// other role ever holds it.
pub fn role_word(workbench_role: bool, requested: u64) -> u64 {
    if workbench_role {
        WB_ROLE_CAPS
    } else {
        requested & !WORKBENCH
    }
}

/// A member's word: what it asked for, cut to the ceiling and its
/// workbench's grants. Applied at spawn and again, from the stored request,
/// on every grant change, so a wider grant restores what a narrower one cut.
pub fn member_caps(requested: u64, ceiling: u64, grants: u64) -> u64 {
    requested & (ceiling | grants)
}

/// The word a new process installs with: `formal/`'s `spawnWord`. A member
/// (`member_grants` is its workbench's grants) is cut to the ceiling and
/// those grants after the role rule; anything else gets the role rule alone,
/// so the workbench bit is struck from every role but the workbench's.
pub fn spawn_word(workbench_role: bool, requested: u64, member_grants: Option<u64>) -> u64 {
    let word = role_word(workbench_role, requested);
    match member_grants {
        Some(grants) => member_caps(word, WB_CEILING, grants),
        None => word,
    }
}
