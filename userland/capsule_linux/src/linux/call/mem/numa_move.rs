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

//! set_mempolicy_home_node and migrate_pages on the one node a guest sees.
//! Every page of a guest is on node 0 already, so a migration moves none
//! and leaves none behind, and node 0 is the only home a range can name.

use crate::linux::abi::errno;
use crate::linux::guest::memory::Memory;

const PAGE: u64 = 4096;
/// Linux refuses a node mask longer than a page of bits.
const MOST_NODES: u64 = PAGE * 8;

/// `set_mempolicy_home_node(start, len, home_node, flags)`: EINVAL for
/// flags, a start off a page or a node other than 0, or a range that wraps;
/// 0 otherwise, the policies of the range being the default one.
pub fn set_mempolicy_home_node(start: u64, len: u64, node: u64, flags: u64) -> u64 {
    let end = len.checked_next_multiple_of(PAGE).and_then(|l| start.checked_add(l));
    match flags != 0 || !start.is_multiple_of(PAGE) || node != 0 || end.is_none() {
        true => errno::fail(errno::EINVAL),
        false => errno::ok(0),
    }
}

/// The node mask at `at`, of `maxnode - 1` bits, as Linux reads it: any
/// node besides node 0 in it, or EFAULT when it cannot be read.
fn other_nodes(mem: &impl Memory, at: u64, maxnode: u64) -> Result<bool, u64> {
    let bits = maxnode.saturating_sub(1);
    if at == 0 || bits == 0 {
        return Ok(false);
    }
    let bytes = (bits.div_ceil(64) * 8) as usize;
    let words = mem.read_at(at, bytes).ok_or(errno::fail(errno::EFAULT))?;
    let mut rest = words.iter().copied().enumerate().map(|(i, b)| if i == 0 { b & !1 } else { b });
    Ok(rest.any(|b| b != 0))
}

/// `migrate_pages(pid, maxnode, old_nodes, new_nodes)`: how many pages
/// could not be moved, which is none. A guest moves only its own pages
/// (pid 0 or its own), EPERM otherwise; a node other than 0 among the new
/// ones is EPERM too, as Linux answers a node outside the allowed set to a
/// caller without CAP_SYS_NICE.
pub fn migrate_pages(mem: &impl Memory, own: u64, a: [u64; 4]) -> u64 {
    let [pid, maxnode, old, new] = a;
    if maxnode > MOST_NODES {
        return errno::fail(errno::EINVAL);
    }
    if let Err(e) = other_nodes(mem, old, maxnode) {
        return e;
    }
    let elsewhere = match other_nodes(mem, new, maxnode) {
        Ok(o) => o,
        Err(e) => return e,
    };
    match (pid as u32 as i32 == 0 || pid as u32 as u64 == own) && !elsewhere {
        true => errno::ok(0),
        false => errno::fail(errno::EPERM),
    }
}
