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
//! service its capabilities admit. A manifest of a tool namespace is held to
//! the local-build list on every kernel (security::local_build::tool_peers),
//! and the whole order is decided there, before anything here.

use alloc::string::String;
use alloc::sync::Arc;

use crate::security::capsule_manifest::CapsuleManifest;
use crate::security::local_build::tool_peers::{decide, Peers};
use crate::security::local_build::tool_trees::tree_of;
use crate::services::registry::listless_admitted;

use super::super::spec::SpawnError;

pub(super) fn peers(
    manifest: &CapsuleManifest,
    name: &str,
) -> Result<Option<Arc<[String]>>, SpawnError> {
    let decision = decide(
        tree_of(manifest.namespace_str()),
        manifest.ipc_peers.as_deref(),
        listless_admitted(cfg!(feature = "nonos-dev-attest")),
    );
    match decision {
        Peers::Signed(list) => Ok(Some(list.iter().map(|p| String::from(p.as_str())).collect())),
        Peers::Open => Ok(None),
        Peers::Tool => {
            let line =
                alloc::format!("[CAP-DENY] tool peers {name}: a tool is held to vfs_pool alone");
            crate::sys::serial::cap_deny(&line);
            Err(SpawnError::NoPeerList)
        }
        Peers::Unlisted => {
            let line =
                alloc::format!("[CAP-DENY] {name}: manifest v3 names no IPC peers; not spawned");
            crate::sys::serial::cap_deny(&line);
            Err(SpawnError::NoPeerList)
        }
    }
}
