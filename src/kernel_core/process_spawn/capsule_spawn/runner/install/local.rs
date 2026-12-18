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

//! The install of a program this machine built (security::local_build): a
//! signed capsule's install without what a manifest gives it: no service
//! endpoint, reply endpoint or namespace. It is created under the same kill
//! protocol as any spawn (settle.rs), and its mark, file root, caps and
//! record are written before it is queued (local_finish.rs), so its first
//! instruction already runs under all of them.

use alloc::{string::String, vec::Vec};

use super::super::super::spec::SpawnError;
use super::super::super::AttestedParent;
use crate::process::core::{create_installing, ProcessState};
use crate::process::stdio_route::Routes;
use crate::security::dev_roots::Authority;

pub(crate) struct LocalParams<'a> {
    /// `local.<measurement prefix>.<n>`: a label only (local_build::rules).
    pub name: &'a str,
    pub elf: &'a [u8],
    /// What local_build::rules::local_admit granted, exactly.
    pub caps: u64,
    /// The image's measurement, as the attestation proved it.
    pub measurement: [u8; 32],
    /// The enrolled slot of this machine's own local-build root, which
    /// proved it: never the vendor's.
    pub authority: Authority,
    /// The one tree the file service lets it reach.
    pub root: Option<String>,
    pub argv: Vec<String>,
    pub stdio: Routes,
    /// The calling process, never one of its threads: the child is its own.
    pub parent: AttestedParent,
}

pub(crate) fn run(params: &LocalParams<'_>) -> Result<u32, SpawnError> {
    if params.elf.is_empty() {
        return Err(SpawnError::FeatureDisabled);
    }
    let (pid, parent) = create_installing(
        params.name,
        ProcessState::Ready,
        super::priority::for_capsule(params.name),
        0,
        Some(params.parent),
    )
    .map_err(|_| SpawnError::ProcessCreation)?;
    let outcome = match super::place::kept(params.parent)
        .and_then(|()| super::parent_live::live(pid, parent))
        .and_then(|()| super::local_finish::finish(params, pid))
    {
        Ok(()) => Ok(pid),
        Err(e) => {
            let e = if super::settle::ended(pid) { SpawnError::Killed } else { e };
            crate::process::exit::teardown(pid, SPAWN_FAILED, false);
            Err(e)
        }
    };
    super::settle::settle(pid, outcome)
}

/// The exit status a spawn that failed half way is torn down with.
const SPAWN_FAILED: i32 = -1;
