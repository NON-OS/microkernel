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

//! VRAM handed out per owner. Every byte not held by an owner reads zero:
//! the whole range is cleared when the allocator is made, and a region is
//! cleared before its owner lets go of it, so no owner sees another or a
//! past the data of the owner (row G7).

mod clear;
mod error;
mod free;
mod heap;
mod owner;
mod place;

pub use clear::{Clear, ClearFault};
pub use error::VramError;
pub use heap::{Vram, PAGE};
pub use owner::{Allocation, Owner};
