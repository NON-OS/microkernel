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

//! Runtime capsule loading: argument, name, cap and child limit rules,
//! trust, slots and the baked app lists, exporting the store load and the
//! child, local child, release child and copy child spawns, and on a
//! development kernel the child of the tool form.

mod args;
mod asked;
mod baked_apps;
mod baked_names;
mod bound;
mod bound_rule;
mod child;
mod child_bounds;
mod child_kept;
mod child_limits;
mod child_pending;
mod child_place;
mod child_refused;
mod copy_child;
mod empty;
mod endpoint;
mod local_child;
mod local_proof;
mod name_rule;
mod named;
mod names;
mod release_child;
mod slot;
mod spawn;
#[cfg(feature = "nonos-staged-load")]
mod staged;
#[cfg(feature = "nonos-dev-attest")]
mod tool_child;
pub(crate) mod tool_parent;
mod trust;

pub(crate) use bound::{installed as child_caps, missing as beyond_parent};
pub(crate) use child::spawn_child;
pub(crate) use child_kept::Placed;
pub(crate) use child_limits::give_back as give_back_places;
pub(crate) use copy_child::spawn_copy_child;
pub(crate) use local_child::spawn_local_child;
pub(crate) use release_child::spawn_release_child;
pub(crate) use spawn::load_capsule_from_vfs;
#[cfg(feature = "nonos-staged-load")]
pub(crate) use staged::{refusals as staged_refusals, start as staged_start};
#[cfg(feature = "nonos-staged-load")]
pub(crate) use staged::{Cleared, StagedRecords};
#[cfg(feature = "nonos-dev-attest")]
pub(crate) use tool_child::{spawn_tool_child, tool_step_one};
