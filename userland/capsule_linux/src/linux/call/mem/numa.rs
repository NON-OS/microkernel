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

//! The NUMA memory policy calls. A guest sees one node, node 0, holding all
//! its memory, as getcpu tells it, so the policy is the default one, a
//! policy asked for is taken as the hint it is on one node, and nothing here
//! says anything about the machine. Telegram asks get_mempolicy as it
//! starts.

use crate::linux::abi::errno;
use crate::linux::guest::memory::Memory;

const MPOL_F_NODE: u64 = 1 << 0;
const MPOL_F_ADDR: u64 = 1 << 1;
const MPOL_F_MEMS_ALLOWED: u64 = 1 << 2;
/// Linux refuses a node mask longer than a page of bits.
const MOST_NODES: u64 = 4096 * 8;

/// `get_mempolicy(mode, nodemask, maxnode, addr, flags)`: the default policy,
/// or node 0 where a node is asked, and an empty node mask, or node 0 alone
/// for MPOL_F_MEMS_ALLOWED. The mask is written as Linux writes it: the
/// words that hold `maxnode - 1` bits.
pub fn get_mempolicy(mem: &impl Memory, mode: u64, mask: u64, maxnode: u64, flags: u64) -> u64 {
    let known = MPOL_F_NODE | MPOL_F_ADDR | MPOL_F_MEMS_ALLOWED;
    let alone = flags & MPOL_F_MEMS_ALLOWED == 0 || flags == MPOL_F_MEMS_ALLOWED;
    if flags & !known != 0 || !alone || maxnode > MOST_NODES {
        return errno::fail(errno::EINVAL);
    }
    if mode != 0 && mem.write_at(mode, &0u32.to_le_bytes()) != 4 {
        return errno::fail(errno::EFAULT);
    }
    if mask == 0 {
        return errno::ok(0);
    }
    let bytes = (maxnode.saturating_sub(1).div_ceil(64) * 8) as usize;
    if bytes == 0 {
        return errno::fail(errno::EINVAL);
    }
    let mut words = alloc::vec![0u8; bytes];
    words[0] = u8::from(flags == MPOL_F_MEMS_ALLOWED);
    match mem.write_at(mask, &words) == bytes as i64 {
        true => errno::ok(0),
        false => errno::fail(errno::EFAULT),
    }
}

/// `set_mempolicy` and `mbind`: on one node every policy places a page the
/// same way, so each is taken as asked.
pub fn set_mempolicy() -> u64 {
    errno::ok(0)
}
