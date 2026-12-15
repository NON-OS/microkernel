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

//! The line a refused place prints (child_limits.rs). Pure: kernel_proofs
//! spawn_bounds holds its text.

extern crate alloc;

use alloc::string::String;

use super::child_pending::PLACES;
use super::child_place::Refused;

/// The `[SPAWN-LIMIT]` line of a refusal of `parent`. A full table is named
/// as such, never as a bound on the children of the parent. None for a
/// holder already torn down.
pub(crate) fn line(parent: u32, tool: bool, depth: usize, why: &Refused) -> Option<String> {
    match why {
        Refused::Bound(live) => Some(alloc::format!(
            "[SPAWN-LIMIT] parent pid={parent} tool={tool} live children={live} depth={depth} \
             refused"
        )),
        Refused::Full => Some(alloc::format!(
            "[SPAWN-LIMIT] parent pid={parent} place table full ({PLACES} spawns in flight) \
             refused"
        )),
        Refused::Ended => None,
    }
}
