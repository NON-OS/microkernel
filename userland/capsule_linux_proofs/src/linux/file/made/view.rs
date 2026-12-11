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

//! The family as /proc shows it (made/view): its processes and their
//! descriptors, as the serve loop lends them for one call.

#[path = "../../../../../capsule_linux/src/linux/file/made/view/proc.rs"]
mod proc;
#[path = "../../../../../capsule_linux/src/linux/file/made/view/shape.rs"]
mod shape;

pub use proc::Proc;
pub use shape::{Open, View};
