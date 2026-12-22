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

//! `sys_capsule_load`: copy a signed capsule's four artifacts in from the
//! installer, hold them, verify and spawn.

mod bounds;
mod copied;
mod copy;
mod errno;
mod handle;
mod held_bytes;
mod hold;
mod parent;
mod request;
mod shelf;
#[cfg(feature = "nonos-staged-load")]
pub(crate) mod stage;
#[cfg(not(feature = "nonos-staged-load"))]
#[path = "stage_off.rs"]
pub(crate) mod stage;
#[cfg(feature = "nonos-staged-load")]
mod stage_bounds;
#[cfg(feature = "nonos-staged-load")]
mod staged;

pub(crate) use bounds::Artifact;
pub(crate) use copied::{forget as forget_copies, Copied};
pub(crate) use copy::read_blob;
pub use handle::sys_capsule_load;
pub(crate) use hold::{give_back, hold};
#[cfg(feature = "nonos-staged-load")]
pub use stage::StageAccount;
