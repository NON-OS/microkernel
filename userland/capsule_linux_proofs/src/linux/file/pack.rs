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

//! The order the pack of a package goes in and out of the store in, and the name
//! the pack of each family has, the closure a run loads packs by, and the pages of
//! a file in pieces, and which kept pages go past the shelf's budget, as they ship.

#[path = "../../../../capsule_linux/src/linux/file/store/pack/closure.rs"]
pub mod closure;
#[path = "../../../../capsule_linux/src/linux/file/store/pack/paths.rs"]
pub mod paths;
#[path = "../../../../capsule_linux/src/linux/file/store/pack/piece_pages.rs"]
pub mod piece_pages;
#[path = "../../../../capsule_linux/src/linux/file/store/pack/refused.rs"]
pub mod refused;
#[path = "../../../../capsule_linux/src/linux/file/store/pack/shelf.rs"]
pub mod shelf;
#[path = "../../../../capsule_linux/src/linux/file/store/pack/swap.rs"]
pub mod swap;
#[path = "../../../../capsule_linux/src/linux/file/store/pack/swap_head.rs"]
pub mod swap_head;

#[path = "../../../../capsule_linux/src/linux/file/store/page_shelf_trim.rs"]
pub mod page_shelf_trim;
#[path = "../../../../capsule_linux/src/linux/file/store/pages.rs"]
pub mod pages;

#[cfg(test)]
mod pack_tests;
#[cfg(test)]
mod page_shelf_trim_tests;
#[cfg(test)]
mod pages_tests;
#[cfg(test)]
mod pieces_tests;
#[cfg(test)]
mod refused_tests;
