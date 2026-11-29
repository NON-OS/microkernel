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

//! Paging is up: the kernel heap's second region, before anything a process
//! does can grow the heap. Every page a process maps costs a record in the
//! kernel heap (memory/heap/manager/init.rs), and on the bootstrap heap alone
//! about 3.5 GiB mapped across the machine filled it.

pub(super) fn init_heap_region() {
    crate::sys::bench::mark(b"vm_ready");
    let mut l = crate::sys::serial::Line::new();
    match crate::memory::heap::init() {
        Ok(size) => {
            l.str(b"[HEAP] second region ").dec((size / (1024 * 1024)) as u64).str(b" MiB").end();
        }
        Err(_) => l.str(b"[HEAP] no second region: the bootstrap heap alone").end(),
    }
    // The buddy vmap allocator backs every kernel stack `allocate_guarded`
    // hands out (process_spawn/kernel_stack.rs). Paging is up by now, so its
    // free lists can be built; every process creator, init included, runs
    // after this.
    if crate::memory::buddy_alloc::init().is_err() {
        let mut l = crate::sys::serial::Line::new();
        l.str(b"[VMAP] buddy allocator init failed").end();
    }
}
