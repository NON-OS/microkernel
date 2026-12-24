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

//! A host memory buffer the memory ran short for, in plain words. The
//! pieces are mapped while the broker gives them (setup/hmb/map.rs); on a
//! machine with little memory free it stops giving, and a buffer below the
//! controller's minimum is not offered. The disk is served without one, as
//! the spec allows, and the line says why.

/// Not even the page that lists the pieces could be had.
pub const NO_LIST: &[u8] =
    b"host memory buffer not offered: too little memory is free for its list; the disk is served without one";
/// Fewer pages than the controller's minimum could be had; the count follows.
pub const BELOW_MINIMUM: &[u8] =
    b"host memory buffer not offered: too little memory is free for the controller's minimum; the disk is served without one, pages had ";

/// Whether `mapped` pages may be offered to a controller whose minimum is
/// `minimum`: some, and no fewer than it asks for.
pub const fn enough(mapped: u32, minimum: u32) -> bool {
    mapped != 0 && mapped >= minimum
}
