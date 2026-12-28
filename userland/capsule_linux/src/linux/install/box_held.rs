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

//! What the packages of the running program hold under the box an image
//! keeps its programs in (guest/links_box.rs), as their install records
//! say: nothing when no closure runs, so a run of no package, or one
//! installed before closures were kept, meets the tree's own programs.

use alloc::vec::Vec;

use crate::linux::guest::links_box::BOX;

/// Every file and link the running closure's packages placed under BOX.
pub fn box_held() -> Vec<Vec<u8>> {
    let Some(names) = crate::linux::file::pack::running() else { return Vec::new() };
    let under = |p: &Vec<u8>| p.len() > BOX.len() && p.starts_with(BOX) && p[BOX.len()] == b'/';
    names
        .iter()
        .filter_map(|n| super::package_record::read(n))
        .flat_map(|m| m.files.into_iter().chain(m.links))
        .filter(under)
        .collect()
}
