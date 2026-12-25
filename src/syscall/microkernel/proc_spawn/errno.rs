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

//! What each refusal of `MkProcSpawn`, signed, local or copy, answers.

use super::super::errnos::{
    ERRNO_ACCES, ERRNO_AGAIN, ERRNO_BUSY, ERRNO_INVAL, ERRNO_NOMEM, ERRNO_NOTSUP, ERRNO_PERM,
    ERRNO_SRCH,
};
use crate::kernel_core::process_spawn::capsule_spawn::{LoadError, SpawnError};

/// ENOEXEC, the Linux value: the program is not an image the ELF loader
/// maps and runs. MkProcSpawn alone answers it, so it is kept beside its
/// one use rather than in errnos.rs, which the extracted modules read.
pub(super) const ERRNO_NOEXEC: i64 = -8;

pub(super) fn errno(e: LoadError) -> i64 {
    match e {
        // The last two: arguments that are not text, or not held by the install.
        LoadError::Manifest
        | LoadError::EmptyImage
        | LoadError::FileRoot
        | LoadError::Args
        | LoadError::Spawn(SpawnError::Argv) => ERRNO_INVAL,
        LoadError::ReservedName | LoadError::BeyondParent | LoadError::BeyondCeiling => ERRNO_PERM,
        LoadError::Busy => ERRNO_BUSY,
        LoadError::Limit => ERRNO_AGAIN,
        // Killed while it was being installed: no such process is left.
        LoadError::Spawn(SpawnError::Killed) => ERRNO_SRCH,
        // No memory for the capability table of the new process.
        LoadError::Spawn(SpawnError::NoMemory) => ERRNO_NOMEM,
        // Proved and admitted, but not an image the loader maps (its reason
        // is on the serial log): no rebuild of the proof can change that, so
        // it is not told as a refusal of authority.
        LoadError::Spawn(SpawnError::ElfLoad) => ERRNO_NOEXEC,
        LoadError::CopyEndpoint => ERRNO_NOTSUP,
        LoadError::TrustAnchor
        | LoadError::NotLocalBuild
        | LoadError::NotAdmittedCopy
        | LoadError::Spawn(_) => ERRNO_ACCES,
        // EINVAL or E2BIG, from the one rule (process/core/start_env.rs).
        LoadError::StartEnv(refused) => refused.errno(),
    }
}
