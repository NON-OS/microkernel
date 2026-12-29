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

//! The first mapping of a boot refused for want of memory, said once with
//! the processes that hold the most: on a machine at the least memory the
//! desktop shell found no heap and ended, and nothing said who held the
//! memory it lacked. Names and sizes only, no pid.

use core::sync::atomic::{AtomicBool, Ordering};

use super::short_rule::{largest, mib};
use super::state::OWNERS;

static SAID: AtomicBool = AtomicBool::new(false);
const SHOWN: usize = 8;

/// `pid` was refused `pages` pages: `why` is "its share" or "no frames".
pub(crate) fn refused(pid: u32, pages: u64, why: &str) {
    if SAID.swap(true, Ordering::Relaxed) {
        return;
    }
    let owners: alloc::vec::Vec<(u32, u64)> =
        OWNERS.lock().iter().map(|o| (o.pid, o.bytes)).collect();
    let total: u64 = owners.iter().map(|o| o.1).sum();
    let free = crate::memory::phys::allocator::phys_total_free_frames() as u64 * 4096;
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[MEM] short: ");
    name(&mut l, pid);
    l.str(b" refused ").dec(pages).str(b" pages (").str(why.as_bytes()).str(b"), ");
    l.dec(mib(free)).str(b" MiB free; processes hold ").dec(mib(total)).str(b" MiB, the most:");
    for (who, bytes) in largest(&owners, SHOWN) {
        l.str(b" ");
        name(&mut l, who);
        l.str(b"=").dec(mib(bytes));
    }
    l.end();
}

fn name(l: &mut crate::sys::serial::Line, pid: u32) {
    match crate::process::core::PROCESS_TABLE.find_by_pid(pid) {
        Some(pcb) => l.who(pcb.name.lock().as_bytes()),
        None => l.str(b"gone"),
    };
}
