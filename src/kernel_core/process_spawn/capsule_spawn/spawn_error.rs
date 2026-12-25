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

//! `SpawnError`: why a verified capsule spawn failed, from a missing image,
//! ELF load and address space faults to rejected certs, manifests and
//! attestations, ceilings, profile refusals, kills and stopped workbenches.

use crate::security::capsule_manifest::ManifestVerifyError;
use crate::security::nonos_id_cert::IdCertVerifyError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnError {
    FeatureDisabled,
    ElfLoad,
    ProcessCreation,
    /// No memory for the capability table of the new process
    /// (capabilities::held::open_process): told to the program as ENOMEM.
    NoMemory,
    AddressSpace,
    EndpointCollision,
    /// The reply inbox name is empty or longer than a process stores.
    InboxName,
    NonosIdCertRejected(IdCertVerifyError),
    ManifestRejected(ManifestVerifyError),
    AttestationRejected,
    /* The boot profile chosen in the menu does not run this capsule. */
    ProfileRefused,
    /// The installed caps go past the image ceiling.
    ImageCeiling,
    /// A manifest without an IPC peer list (schema v3), refused outside a
    /// development kernel (INT-2026-001).
    NoPeerList,
    /// A tool start whose signed namespace names no tool tree, or another
    /// tree than the service name it was chosen by.
    ToolNamespace,
    /// The process, or the thread that spawned it, was killed while it was
    /// installed (runner/install/place.rs). What the spawn had published is
    /// taken back and the capsule never runs; a caller that retries on a
    /// failed creation must not take this for one.
    Killed,
    /// The process is in a developer workbench that is revoked, paused or
    /// gone, so nothing new may run in it.
    WorkbenchStopped,
    /// A tool start whose first argument word, empty words dropped, begins
    /// with the start header byte 0x01 (tool_capsules/tool_argv.rs).
    StartHeader,
    /// The argv passes `ARGV_BYTES_MAX` or `ARGV_WORDS_MAX` at the install
    /// (`process/core/argv.rs`), which would leave the process none: EINVAL.
    Argv,
    /// The attested parent of the spawn ended before its child entered the
    /// process table (ADR 0004, C2 of the fourth review): EPERM.
    #[cfg(feature = "nonos-staged-load")]
    ParentEnded,
}

impl From<IdCertVerifyError> for SpawnError {
    fn from(e: IdCertVerifyError) -> Self {
        SpawnError::NonosIdCertRejected(e)
    }
}

impl From<ManifestVerifyError> for SpawnError {
    fn from(e: ManifestVerifyError) -> Self {
        SpawnError::ManifestRejected(e)
    }
}
