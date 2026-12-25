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

//! `message` renders a `SpawnError` as a boot log line for a capsule, from
//! feature off and ELF load failure to rejected cert, manifest or
//! attestation, profile, image ceiling and peer list refusals.

extern crate alloc;

use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;

pub(super) fn message(prefix: &str, err: SpawnError) -> alloc::string::String {
    match err {
        SpawnError::FeatureDisabled => alloc::format!("{}: not built into this kernel", prefix),
        SpawnError::ElfLoad => alloc::format!("{}: capsule ELF load failed", prefix),
        SpawnError::ProcessCreation => alloc::format!("{}: process creation failed", prefix),
        SpawnError::NoMemory => alloc::format!("{prefix}: no memory for its capability table"),
        SpawnError::AddressSpace => {
            alloc::format!("{}: address space allocation failed", prefix)
        }
        SpawnError::EndpointCollision => {
            alloc::format!("{}: service endpoint registration failed", prefix)
        }
        SpawnError::InboxName => alloc::format!("{}: reply inbox name refused", prefix),
        SpawnError::NonosIdCertRejected(reason) => super::cert_reason::message(prefix, reason),
        SpawnError::ManifestRejected(reason) => super::manifest_reason::message(prefix, reason),
        SpawnError::AttestationRejected => {
            alloc::format!("{}: capsule ZK attestation failed", prefix)
        }
        SpawnError::ProfileRefused => {
            alloc::format!("{}: not started under this boot profile", prefix)
        }
        SpawnError::ImageCeiling => {
            alloc::format!("{}: refused, its caps exceed the image ceiling", prefix)
        }
        SpawnError::NoPeerList => {
            alloc::format!("{}: refused, its manifest names no IPC peers (schema v3)", prefix)
        }
        SpawnError::ToolNamespace => {
            alloc::format!("{}: refused, a tool start of another namespace", prefix)
        }
        SpawnError::Killed => alloc::format!("{}: killed while it was being installed", prefix),
        SpawnError::WorkbenchStopped => {
            alloc::format!("{}: the developer workbench it runs in is stopped", prefix)
        }
        SpawnError::StartHeader => {
            alloc::format!("{}: refused, its first argument is a start header", prefix)
        }
        SpawnError::Argv => alloc::format!("{prefix}: refused, its arguments pass the bound"),
        #[cfg(feature = "nonos-staged-load")]
        SpawnError::ParentEnded => alloc::format!("{prefix}: its attested parent ended"),
    }
}
