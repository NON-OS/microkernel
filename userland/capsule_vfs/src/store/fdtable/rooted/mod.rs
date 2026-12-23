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

//! Links made by a caller the kernel holds to a root (ADR 0006, the links
//! pages): where one may stand, how its target is read, and how it is made
//! and read under that root.

pub mod budget;
mod fold;
mod make;
mod moves;
pub mod place;
mod stamp;
pub mod sweep;

pub use fold::fold_within;
pub use place::hidden_trees;
pub use stamp::Stamp;
