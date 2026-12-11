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

//! `narrow`: the grants of a child, never wider than those of its parent.

use alloc::vec::Vec;

use super::types::Grants;

/// What both `parent` holds and `asked` names: the labels in both, the
/// tools in both, the network only if both have it. The result is covered
/// by `parent` whatever `asked` is, so a fork, or text a thought was given,
/// can only keep or drop authority.
pub fn narrow(parent: &Grants, asked: &Grants) -> Grants {
    let (a, b) = (parent.labels(), asked.labels());
    let mut labels = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            labels.push(a[i]);
            i += 1;
            j += 1;
        } else if a[i] < b[j] {
            i += 1;
        } else {
            j += 1;
        }
    }
    Grants::new(labels, parent.tools & asked.tools, parent.network && asked.network)
}
