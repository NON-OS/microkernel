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

//! The one copy of the loader's page tables into the kernel table pool
//! (nonos-ro-page-tables), on the boot CPU before any other starts: the
//! tree is copied whole into pool tables, the direct map's 1 GiB leaves
//! as 2 MiB leaves (table_copy.rs), the root loaded with every translation
//! dropped, and each old table wiped and freed, a pool one to the pool.
//! Every pool block is read-only in the copy before it is loaded.
//! A copy short of a table gives its frames back and the boot stops.

use super::table_copy::{copy, Tables};
use super::table_pool::slot;
use crate::memory::addr::PhysAddr;
use crate::memory::layout::{DIRECTMAP_BASE, DIRECTMAP_SIZE};

struct Live;

impl Tables for Live {
    fn entry(&self, table: u64, i: usize) -> Option<u64> {
        // SAFETY: a table of the running tree, read whole through the
        // direct map; nothing writes it during the copy, interrupts off.
        slot(table, i).map(|p| unsafe { core::ptr::read_volatile(p) })
    }
    fn fresh(&mut self) -> Option<u64> {
        super::table_frames::take().map(|p| p.as_u64())
    }
    fn set(&mut self, table: u64, i: usize, value: u64) {
        if let Some(p) = slot(table, i) {
            // SAFETY: a fresh table of the copy, which no CPU walks yet.
            super::entry_store::store(unsafe { &mut *p }, value);
        }
    }
}

fn in_direct_map(va: u64) -> bool {
    va.wrapping_sub(DIRECTMAP_BASE) < DIRECTMAP_SIZE
}

/// The root `old` copied into the pool and running, or None.
///
/// # Safety
/// The boot CPU alone, interrupts off, `old` the running root, and no
/// table of its tree named anywhere but in it.
pub unsafe fn adopt(old: u64) -> Option<u64> {
    let c = match copy(old, &mut Live, &in_direct_map) {
        Ok(c) => c,
        Err(taken) => {
            taken.into_iter().for_each(|f| super::table_frames::give(PhysAddr::new(f)));
            return None;
        }
    };
    if !super::table_pool::guard_all(c.root) {
        c.fresh.into_iter().for_each(|f| super::table_frames::give(PhysAddr::new(f)));
        return None;
    }
    // SAFETY: the copy maps every address as the running tree does.
    unsafe { crate::arch::x86_64::paging::adopt_root(c.root) };
    super::table_pool::start_guarding();
    for &f in &c.old {
        let Some(p) = slot(f, 0) else { continue };
        // SAFETY: no CPU walks the old tree since the load above.
        super::entry_store::clear(unsafe { &mut *(p as *mut [u64; 512]) });
        if !super::table_pool::give(PhysAddr::new(f)) {
            let _ = crate::memory::phys::free_zeroed(crate::memory::phys::Frame(f));
        }
    }
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[VM] tables copied into the pool, old freed: ").dec(c.old.len() as u64).end();
    Some(c.root)
}
