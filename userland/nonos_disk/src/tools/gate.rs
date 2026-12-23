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

//! Whether an install may give its target a tools partition (adr/0024,
//! copy, "The kernel identity"): the kernel it writes is the running one,
//! and the target is on no backend of the disk the running kernel serves
//! the toolchains from. The answers come from the kernel; this decides
//! alone, so both installers decide alike. A refusal is an install with no
//! tools partition, never a failed install.

/// What the kernel answered, for one target.
pub struct ToolsFacts<'a> {
    /// `MkAttestStatus` kernel_blake3, or the errno it failed with.
    pub measured: Result<[u8; 32], i64>,
    /// The kernel file the install writes to the ESP, the very bytes.
    pub kernel_file: &'a [u8],
    /// The backend code of the disk the kernel keeps, from the in-use
    /// record; `None` when it names none.
    pub kept_backend: Option<u8>,
    /// The backend code of the target in that record numbering; `None` for
    /// a driver the record has no code for.
    pub target_backend: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolsRefusal {
    /// `MkAttestStatus` failed with this errno.
    Unmeasured(i64),
    /// The kernel file is not the kernel the loader measured.
    OtherKernel,
    /// The kernel names no disk it serves the toolchains from.
    KeptUnknown,
    /// The target is on a driver the in-use record has no code for.
    TargetUncoded,
    /// The target is on the backend of the kept disk. The record carries
    /// no instance or unit an installer can match, so the whole backend is
    /// refused rather than a disk told apart by a count.
    SharesKept,
}

pub fn tools_gate(facts: &ToolsFacts<'_>) -> Result<(), ToolsRefusal> {
    let measured = facts.measured.map_err(ToolsRefusal::Unmeasured)?;
    if !super::is_running_kernel(facts.kernel_file, &measured) {
        return Err(ToolsRefusal::OtherKernel);
    }
    let kept = facts.kept_backend.ok_or(ToolsRefusal::KeptUnknown)?;
    let target = facts.target_backend.ok_or(ToolsRefusal::TargetUncoded)?;
    if target == kept {
        return Err(ToolsRefusal::SharesKept);
    }
    Ok(())
}
