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

//! Verified capsule spawning: the spec and errors, attested parents, the
//! runner with its tiers and local and copy installs, store loading, extra
//! app instances, and the launch trace.

pub(crate) mod admitted_copies;
mod attested_parent;
mod from_vfs;
mod instance;
pub(crate) mod launch_trace;
mod parent_bind;
#[cfg(feature = "nonos-staged-load")]
mod parent_rule;
mod runner;
mod spawn_error;
mod spec;

pub(crate) use attested_parent::AttestedParent;
#[cfg(feature = "nonos-staged-load")]
pub(crate) use runner::spawn_staged;
#[cfg(feature = "nonos-staged-load")]
pub(crate) use runner::StagedRun;
pub(crate) use runner::{classify_tier, takes_system_name, Tier};
pub(crate) use runner::{spawn_copy_install, spawn_local_install, CopyParams, LocalParams};
pub use runner::{spawn_verified, spawn_verified_with_argv};
pub(crate) use runner::{spawn_verified_as, spawn_verified_start, Start, ToolStart};
pub use spec::{CapsuleSpecVerified, SpawnError};
// Runtime capsule loading from the VFS store, driven by the install syscall.
pub(crate) use from_vfs::validity_now_ms;
pub(crate) use from_vfs::{
    beyond_parent, child_caps, give_back_places, load_capsule_from_vfs, spawn_child,
    spawn_copy_child, spawn_local_child, spawn_release_child, tool_parent,
};
#[cfg(feature = "nonos-dev-attest")]
pub(crate) use from_vfs::{spawn_tool_child, tool_step_one};
#[cfg(feature = "nonos-staged-load")]
pub(crate) use from_vfs::{staged_refusals, staged_start, Cleared, StagedRecords};
pub use from_vfs::{CapsuleArtifacts, LoadError};
// Spawning an extra window instance of an embedded, attested app capsule.
pub(crate) use instance::spawn_next_held;
pub use instance::{spawn_next as spawn_next_instance, InstanceEndpoint, InstanceSpawn};
