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

//! The IPC peer list a capsule is held to, taken from its verified manifest
//! (INT-2026-001). A v3 manifest carries none; only a development kernel
//! spawns one, and outside it the capsule is refused rather than given every
//! service its capabilities admit.

use alloc::string::String;
use alloc::sync::Arc;

use crate::security::capsule_manifest::CapsuleManifest;
use crate::services::registry::listless_admitted;

use super::super::spec::SpawnError;

pub(super) fn peers(
    manifest: &CapsuleManifest,
    name: &str,
) -> Result<Option<Arc<[String]>>, SpawnError> {
    if let Some(list) = &manifest.ipc_peers {
        return Ok(Some(list.iter().map(|p| String::from(p.as_str())).collect()));
    }
    if listless_admitted(cfg!(feature = "nonos-dev-attest")) {
        return Ok(None);
    }
    crate::log::warn!("[CAP-DENY] {}: manifest v3 names no IPC peers; not spawned", name);
    Err(SpawnError::NoPeerList)
}
