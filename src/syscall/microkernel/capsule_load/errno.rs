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

//! `load_errno` maps each `LoadError` from the capsule loader to the negative
//! errno `sys_capsule_load` returns: malformed input is `EINVAL`, rejected
//! verification `EACCES`, an endpoint collision `EEXIST`.

use crate::kernel_core::process_spawn::capsule_spawn::{LoadError, SpawnError};
use crate::syscall::microkernel::errnos::{
    ERRNO_ACCES, ERRNO_AGAIN, ERRNO_BUSY, ERRNO_EXIST, ERRNO_INVAL, ERRNO_NOMEM, ERRNO_PERM,
    ERRNO_SRCH,
};

// Map a loader failure to the negative errno the syscall returns. A malformed
// manifest is an invalid argument; a rejected signature, manifest, or
// attestation, and a trust-anchor decode failure, surface as access denied. A
// collision on the service or reply endpoint means a live instance already
// holds the name, which is a conflict rather than a verification failure and
// must not be reported as one.
pub(super) fn load_errno(e: LoadError) -> i64 {
    match e {
        LoadError::Manifest => ERRNO_INVAL,
        // An empty image read from the store (B-02).
        LoadError::EmptyImage => ERRNO_INVAL,
        LoadError::Spawn(SpawnError::EndpointCollision) => ERRNO_EXIST,
        // Killed while it was being installed: no such process is left.
        LoadError::Spawn(SpawnError::Killed) => ERRNO_SRCH,
        // No memory for the capability table of the new process.
        LoadError::Spawn(SpawnError::NoMemory) => ERRNO_NOMEM,
        // A name the image reserves, or outside those of the publisher.
        LoadError::ReservedName => ERRNO_PERM,
        // The attested parent ended before the child entered the table (C2).
        #[cfg(feature = "nonos-staged-load")]
        LoadError::Spawn(SpawnError::ParentEnded) => ERRNO_PERM,
        // More than its parent holds, from a parent that is no launcher.
        LoadError::BeyondParent => ERRNO_PERM,
        // Raised only by the strict load of MkProcSpawn, never by this one.
        LoadError::Busy => ERRNO_BUSY,
        LoadError::Limit => ERRNO_AGAIN,
        // The refusals of the local form: raised only by MkProcSpawn, never by
        // this load. Each is a refusal of authority or of a malformed root.
        LoadError::BeyondCeiling => ERRNO_PERM,
        LoadError::FileRoot => ERRNO_INVAL,
        LoadError::NotLocalBuild => ERRNO_ACCES,
        // The refusals of the copy form: raised only by MkProcSpawn.
        LoadError::NotAdmittedCopy => ERRNO_ACCES,
        LoadError::CopyEndpoint => ERRNO_PERM,
        // A start header whose environment breaks the rule (start_env.rs).
        LoadError::StartEnv(refused) => refused.errno(),
        // Arguments that are not text, or that the install would not hold.
        LoadError::Args | LoadError::Spawn(SpawnError::Argv) => ERRNO_INVAL,
        LoadError::TrustAnchor | LoadError::Spawn(_) => ERRNO_ACCES,
    }
}
