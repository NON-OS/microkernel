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
//! How the gate shares a class agents among its members.

use alloc::vec::Vec;

/// Each member share of the agents of the class: as even as can be, the first
/// members taking the rest, and every member at least one.
pub fn shares(agents: u32, members: usize) -> Vec<usize> {
    let n = members.max(1);
    let (each, rest) = (agents as usize / n, agents as usize % n);
    (0..members).map(|i| (each + usize::from(i < rest)).max(1)).collect()
}
