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

//! `spawn_vfs_capsule`: checks the VFS pool capsule against the baked trust
//! anchor and starts it as `vfs_pool` on port 4104, asking for IPC, Memory
//! and StoreWrite.

use super::embed::{VFS_ATTESTATION_BYTES, VFS_ELF, VFS_MANIFEST_BYTES, VFS_NONOS_ID_CERT_BYTES};
use super::reader::ToolchainReader;
use super::state;
use crate::capabilities::Capability;
use crate::kernel_core::process_spawn::capsule_spawn::{self, CapsuleSpecVerified, Start};
use crate::security::nonos_id_cert::IdCertVerifyError;
use crate::security::nonos_trust_anchor::{
    decode as decode_trust_anchor, BAKED_TRUST_ANCHOR_POLICY,
};

pub use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;

const SERVICE_NAME: &str = "vfs_pool";
const SERVICE_PORT: u32 = 4104;
const REPLY_PORT: u32 = 4105;
const TARGET_TRIPLE: &str = env!("NONOS_USER_TARGET");

// CAP_VFS is the caller-facing gate, not the bit of the capsule. The
// capsule itself only needs IPC + Memory. Manifest is the source
// of truth at spawn time.
/// The inbox the replies of the capsule are addressed to.
const REPLY_INBOX: &str = "endpoint.4294967301";

/// DrivePackages, the right to read the package drive mounted at /pkg, for
/// a development kernel alone: only a development seal puts it in the vfs
/// manifest (CAPSULE_DEV_OPTIONAL_CAPS), until the release trust set is
/// sealed again with it.
const fn dev_drive_packages() -> u64 {
    if cfg!(feature = "nonos-dev-attest") {
        Capability::DrivePackages.bit()
    } else {
        0
    }
}

pub fn spawn_vfs_capsule() -> Result<(), SpawnError> {
    let trust_anchor = decode_trust_anchor(BAKED_TRUST_ANCHOR_POLICY)
        .map_err(|_| SpawnError::NonosIdCertRejected(IdCertVerifyError::TrustAnchorPolicy))?;

    let spec = CapsuleSpecVerified {
        name: SERVICE_NAME,
        service_port: SERVICE_PORT,
        reply_inbox: REPLY_INBOX,
        reply_port: REPLY_PORT,
        elf: VFS_ELF,
        nonos_id_cert_bytes: VFS_NONOS_ID_CERT_BYTES,
        manifest_bytes: VFS_MANIFEST_BYTES,
        attestation_trailer: VFS_ATTESTATION_BYTES,
        target_triple: TARGET_TRIPLE,
        requested_caps: Capability::IPC.bit()
            | Capability::Memory.bit()
            | crate::capabilities::serial_debug_cap()
            | Capability::StoreWrite.bit()
            | dev_drive_packages(),
        debug_tag: b"[VFS-DEBUG] load_elf_executable error:",
    };
    // The toolchain reader mark is written in the install, before the pid
    // first runs, so its first MkToolchainList already finds it.
    let start = Start { tool: None, holder: None, toolchains: Some(ToolchainReader::vfs()) };
    let routes = crate::process::stdio_route::Routes::DEFAULT;
    let pid =
        capsule_spawn::spawn_verified_start(&spec, &trust_anchor, None, None, None, routes, start)?;
    state::set_alive(pid);
    Ok(())
}
