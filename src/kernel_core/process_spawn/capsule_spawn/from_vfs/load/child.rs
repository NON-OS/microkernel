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

//! `MkProcSpawn`'s load: a signed program started as the caller's own child.
//!
//! Every admission check the capsule load runs, runs here: the manifest, the
//! endpoint names against the publisher's namespace, the requested set
//! against the manifest, the certificate under the trust anchor, the payload
//! hash and the attestation. What differs is the bound and the parent. The
//! child's capabilities must sit inside the caller's own with no launcher
//! exemption, and the parent is always the caller: no broker attribution.

use super::super::artifacts::CapsuleArtifacts;
use super::super::error::LoadError;
use crate::kernel_core::process_spawn::capsule_spawn::{spawn_verified_as, CapsuleSpecVerified};
use crate::security::capsule_manifest::decode as decode_manifest;

pub(crate) fn spawn_child(
    artifacts: CapsuleArtifacts,
    requested_caps: u64,
    args: &[u8],
    stdio: crate::process::stdio_route::Routes,
) -> Result<u32, LoadError> {
    let caller = crate::process::current_pid().ok_or(LoadError::BeyondParent)?;
    // The bounds are the process's: its children are its threads' children.
    let hold = super::child_limits::check(crate::process::current_process_id().unwrap_or(caller))?;
    let manifest = decode_manifest(&artifacts.manifest).map_err(|_| LoadError::Manifest)?;
    let slot = super::slot::free(&manifest)?;
    super::names::check(slot.service, slot.reply, manifest.namespace_str())?;
    let requested = super::asked::within_manifest(&manifest, requested_caps, slot.service)?;
    let held = crate::process::caps::bits(caller).ok_or(LoadError::BeyondParent)?;
    let gap = super::bound::strict_missing(super::bound::installed(&manifest, requested), held);
    if gap != 0 {
        let line = alloc::format!(
            "[CAP-DENY] spawn: parent pid={caller} child={} missing caps {gap:#x}",
            slot.service
        );
        crate::sys::serial::println(line.as_bytes());
        return Err(LoadError::BeyondParent);
    }
    super::empty::refused(&artifacts.elf, slot.service)?;
    let spec = CapsuleSpecVerified {
        name: slot.service,
        service_port: slot.service_port,
        reply_inbox: slot.reply,
        reply_port: slot.reply_port,
        elf: &artifacts.elf,
        nonos_id_cert_bytes: &artifacts.cert,
        manifest_bytes: &artifacts.manifest,
        attestation_trailer: &artifacts.trailer,
        target_triple: manifest.target_triple_str(),
        requested_caps: requested,
        debug_tag: b"[PROC-SPAWN] elf error:",
    };
    let (trust, now_ms) = super::trust::trust_and_now()?;
    // Installed under its own process with its place, or refused.
    let parent = crate::kernel_core::process_spawn::capsule_spawn::AttestedParent::own_process()
        .ok_or(LoadError::BeyondParent)?
        .placed(hold.placed());
    spawn_verified_as(&spec, &trust, now_ms, Some(parent), Some(exact_argv(args)), stdio)
        .map_err(LoadError::Spawn)
}

/// The argument vector exactly as sent: NUL separates, and an empty argument
/// stays one, so `prog -c ""` reaches the child as three arguments.
pub(super) fn exact_argv(args: &[u8]) -> alloc::vec::Vec<alloc::string::String> {
    args.split(|&b| b == 0)
        .map(|s| alloc::string::String::from_utf8_lossy(s).into_owned())
        .collect()
}
