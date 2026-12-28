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

//! The box links of the running image (links_box.rs), from what its
//! packages' install records say each holds under BOX.

use alloc::vec::Vec;

/// The links that stand an image's kept programs in for the tree's, in a
/// run of it; none in any other run.
pub fn own() -> Vec<(Vec<u8>, Vec<u8>)> {
    super::links_box::overlay(&crate::linux::install::box_held())
}
