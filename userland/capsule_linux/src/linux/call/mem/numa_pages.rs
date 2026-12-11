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

//! move_pages on the one node a guest sees. Every page a guest holds is on
//! node 0, so asking where its pages are and asking to move them there
//! answer the same status for each: 0 for a page that is backed, -ENOENT
//! for one reserved and never backed, -EFAULT for an address in no mapping.
//! A node other than 0 is not there to move to, which Linux answers ENODEV.

use crate::linux::abi::errno;
use crate::linux::guest::memory::Memory;
use crate::linux::guest::Region;

const MPOL_MF_MOVE: u64 = 2;
const MPOL_MF_MOVE_ALL: u64 = 4;

/// `move_pages(pid, count, pages, nodes, status, flags)`, in the order
/// Linux refuses: unknown flags EINVAL, MPOL_MF_MOVE_ALL EPERM (it needs
/// CAP_SYS_NICE, which no guest holds), a pid below zero ESRCH, any process
/// but the caller EPERM; then page by page, EFAULT for an array that cannot
/// be read or written. `regions` is the address space of the caller.
pub fn move_pages(mem: &impl Memory, regions: &[Region], own: u64, a: [u64; 6]) -> u64 {
    let [pid, count, pages, nodes, status, flags] = a;
    let (pid, flags) = (u64::from(pid as u32), u64::from(flags as u32));
    if flags & !(MPOL_MF_MOVE | MPOL_MF_MOVE_ALL) != 0 {
        return errno::fail(errno::EINVAL);
    }
    if flags & MPOL_MF_MOVE_ALL != 0 {
        return errno::fail(errno::EPERM);
    }
    match pid as u32 as i32 {
        gone if gone < 0 => return errno::fail(errno::ESRCH),
        other if other != 0 && pid != own => return errno::fail(errno::EPERM),
        _ => {}
    }
    for i in 0..count {
        let Some(page) = word(mem, pages, i, 8) else {
            return errno::fail(errno::EFAULT);
        };
        match (nodes != 0).then(|| word(mem, nodes, i, 4)) {
            Some(None) => return errno::fail(errno::EFAULT),
            Some(Some(node)) if node != 0 => return errno::fail(errno::ENODEV),
            _ => {}
        }
        let found: i32 = match backed(regions, page) {
            Some(true) => 0,
            Some(false) => -(errno::ENOENT as i32),
            None => -(errno::EFAULT as i32),
        };
        let slot = i.checked_mul(4).and_then(|o| status.checked_add(o));
        if slot.is_none_or(|at| mem.write_at(at, &found.to_le_bytes()) < 4) {
            return errno::fail(errno::EFAULT);
        }
    }
    errno::ok(0)
}

/// Whether the page at `addr` is backed, None when it lies in no span.
fn backed(regions: &[Region], addr: u64) -> Option<bool> {
    regions.iter().find(|r| r.at <= addr && addr - r.at < r.len).map(|r| r.backed)
}

/// Entry `i` of an array of `size`-byte words at `base`, zero-extended.
fn word(mem: &impl Memory, base: u64, i: u64, size: u64) -> Option<u64> {
    let at = i.checked_mul(size).and_then(|o| base.checked_add(o))?;
    let raw = mem.read_at(at, size as usize)?;
    let mut wide = [0u8; 8];
    wide[..raw.len().min(8)].copy_from_slice(&raw[..raw.len().min(8)]);
    Some(u64::from_le_bytes(wide))
}
