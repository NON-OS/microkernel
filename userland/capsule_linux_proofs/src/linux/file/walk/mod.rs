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

//! The path walk of the Linux personality, mounted as it ships: the walk core
//! and its state, with `..` at the root counted by the `clamp` beside it,
//! and the walk a call makes over a guest (path.rs, step.rs), whose links
//! are the table of the guest (link.rs here).

#[path = "../../../../../capsule_linux/src/linux/file/walk/state.rs"]
mod state;
#[path = "../../../../../capsule_linux/src/linux/file/walk/walk_core.rs"]
pub mod walk_core;

mod link;
#[path = "../../../../../capsule_linux/src/linux/file/walk/path.rs"]
mod path;
#[path = "../../../../../capsule_linux/src/linux/file/walk/step.rs"]
mod step;

pub use path::{walk, walk_under};
pub use step::{follow, Step};
pub use walk_core::walk_with;

#[cfg(test)]
mod walk_bound_tests;
#[cfg(test)]
mod walk_tests;
