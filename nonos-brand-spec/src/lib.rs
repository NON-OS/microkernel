// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The NØNOS brand as data, one source for the bootloader, first-boot setup,
//! the installer and the desktop: the palette as named tokens, the spacing
//! grid, the type ramp, the motion curves and durations, and the Ø as vector
//! geometry with a coverage rasterizer that is crisp at any size. No
//! allocation, no floating point and no dependencies, so the UEFI loader and
//! every capsule build it as it is.

#![no_std]

pub mod contrast;
pub mod grid;
pub mod logo;
pub mod mark;
pub mod mark_geometry;
pub mod motion;
pub mod palette;
pub mod path;
mod path_fill;
mod path_tokens;
pub mod type_ramp;
