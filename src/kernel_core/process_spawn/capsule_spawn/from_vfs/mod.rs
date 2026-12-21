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

//! Capsule loading from the store: artifacts, `LoadError`, the load and
//! child spawn paths, and the validity clock for certificate checks.

mod artifacts;
mod error;
mod load;
mod validity_clock;

pub use artifacts::CapsuleArtifacts;
pub use error::LoadError;
pub(crate) use load::{
    beyond_parent, child_caps, give_back_places, load_capsule_from_vfs, spawn_child,
    spawn_copy_child, spawn_local_child, spawn_release_child, tool_parent, Placed,
};
#[cfg(feature = "nonos-dev-attest")]
pub(crate) use load::{spawn_tool_child, tool_step_one};
#[cfg(feature = "nonos-staged-load")]
pub(crate) use load::{staged_refusals, staged_start, Cleared, StagedRecords};
pub(crate) use validity_clock::validity_now_ms;
