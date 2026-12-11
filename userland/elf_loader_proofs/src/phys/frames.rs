// NONOS Operating System (AGPL-3.0-or-later)
//! Frames handed out and back, the mapping calls of the kernel, and what is left.

use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::types::PagePermissions;

use super::leaves::{frame_addr, map, page_in_asid};
use super::machine::{with, PAGE};

/// Map `va` in `asid` to the frame at `pa` with `perms`, replacing what was
/// there, as the paging manager `map_page_in_asid` does.
pub fn map_page_in_asid(
    asid: u32,
    va: VirtAddr,
    pa: PhysAddr,
    perms: PagePermissions,
) -> Result<(), ()> {
    let index =
        with(|m| m.frames.iter().position(|f| f.0.as_ptr() as u64 == pa.as_u64())).ok_or(())?;
    map(asid, va.as_u64(), index, perms);
    Ok(())
}

/// `map_page_in_asid` where nothing is mapped: refused, nothing written,
/// where a leaf is, as the fresh install of the kernel refuses it.
pub fn map_page_fresh_in_asid(
    asid: u32,
    va: VirtAddr,
    pa: PhysAddr,
    perms: PagePermissions,
) -> Result<(), ()> {
    if page_in_asid(asid, va).is_some() {
        return Err(());
    }
    map_page_in_asid(asid, va, pa, perms)
}

/// The next free frame, as the next-fit allocator hands one out.
pub fn allocate_frame() -> Option<PhysAddr> {
    let index = with(|m| {
        let i = m.allocated.iter().position(|a| !a)?;
        m.allocated[i] = true;
        Some(i)
    })?;
    Some(frame_addr(index))
}

/// Give the frame at `pa` back.
pub fn deallocate_frame(pa: PhysAddr) -> Result<(), ()> {
    with(|m| {
        let i = m.frames.iter().position(|f| f.0.as_ptr() as u64 == pa.as_u64()).ok_or(())?;
        m.allocated[i] = false;
        Ok(())
    })
}

/// Frames handed out that no leaf of any address space maps: what a
/// teardown, which frees what the tables reach, can never give back.
pub fn orphans() -> usize {
    with(|m| {
        (0..m.frames.len())
            .filter(|i| m.allocated[*i] && !m.leaves.values().any(|l| l.0 == *i))
            .count()
    })
}

/// Frames handed out and not given back.
pub fn in_use() -> usize {
    with(|m| m.allocated.iter().filter(|a| **a).count())
}

/// `page_in_asid` with the walk and `f` together, as the paging manager
/// `with_page_in_asid` runs them under its lock. The model has one thread,
/// so nothing can come between them here either.
pub fn with_page_in_asid<R>(
    asid: u32,
    va: VirtAddr,
    f: impl FnOnce(Option<(PhysAddr, PagePermissions)>) -> R,
) -> R {
    f(page_in_asid(asid, va))
}

/// Take `asid` out of the model as a teardown takes a space out of the
/// manager: none of its pages is found from here on.
pub fn take(asid: u32) {
    with(|m| m.leaves.retain(|(a, _), _| *a != asid));
}
