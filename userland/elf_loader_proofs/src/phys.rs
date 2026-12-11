// NONOS Operating System (AGPL-3.0-or-later)
//! Physical memory as consecutive 4 KiB frames, and one address space
//! 4 KiB leaves over them, per test thread.
//!
//! Frame `i + 1` follows frame `i` in memory as the next-fit allocator hands
//! frames out (src/memory/phys/allocator/alloc.rs:42-50), so a store that
//! runs off the end of frame `i` lands in frame `i + 1` here as it would on
//! the machine.

use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::types::PagePermissions;

pub const PAGE: usize = 4096;

#[repr(C, align(4096))]
struct Frame([u8; PAGE]);

struct Machine {
    frames: Box<[Frame]>,
    leaves: BTreeMap<(u32, u64), (usize, PagePermissions)>,
    translations: u64,
    allocated: Vec<bool>,
}

thread_local! {
    static MACHINE: RefCell<Option<Machine>> = const { RefCell::new(None) };
    /// Free frames the machine has beyond the model, which
    /// total_free_frames reports with them: plenty unless a test says not.
    static BEYOND: core::cell::Cell<usize> = const { core::cell::Cell::new(1 << 20) };
}

/// Free frames the machine has beyond those of the model, until the next call.
pub fn set_free_beyond(frames: usize) {
    BEYOND.with(|b| b.set(frames));
}

/// The model free frames and those beyond it, as the allocator counts them.
pub fn total_free_frames() -> usize {
    let own = with(|m| m.allocated.iter().filter(|a| !**a).count());
    own + BEYOND.with(|b| b.get())
}

/// A fresh machine of `count` zeroed frames and no mappings.
pub fn boot(count: usize) {
    set_free_beyond(1 << 20);
    let frames = (0..count).map(|_| Frame([0; PAGE])).collect::<Vec<_>>().into_boxed_slice();
    MACHINE.with(|m| {
        *m.borrow_mut() = Some(Machine {
            frames,
            leaves: BTreeMap::new(),
            translations: 0,
            allocated: vec![false; count],
        })
    });
}

/// Map the page at `page_va` in `asid` to frame `index` with `perms`.
pub fn map(asid: u32, page_va: u64, index: usize, perms: PagePermissions) {
    assert_eq!(page_va % PAGE as u64, 0);
    with(|m| {
        assert!(index < m.frames.len());
        m.leaves.insert((asid, page_va), (index, perms));
    });
}

/// The permissions `page_va` is mapped with in `asid`, if it is.
pub fn perms(asid: u32, page_va: u64) -> Option<PagePermissions> {
    with(|m| m.leaves.get(&(asid, page_va)).map(|l| l.1))
}

/// How many translations have been asked for since `boot`.
pub fn translations() -> u64 {
    with(|m| m.translations)
}

/// The bytes of frame `index`.
pub fn frame(index: usize) -> Vec<u8> {
    with(|m| m.frames[index].0.to_vec())
}

/// The "physical" address of frame `index`: its host address.
pub fn frame_addr(index: usize) -> PhysAddr {
    with(|m| PhysAddr::new(m.frames[index].0.as_ptr() as u64))
}

/// The address `va` resolves to in `asid`, as the paging manager
/// `translate_in_asid` answers it: the frame plus the offset in the page.
pub fn translate_in_asid(asid: u32, va: VirtAddr) -> Option<PhysAddr> {
    let v = va.as_u64();
    let page = v & !(PAGE as u64 - 1);
    let index = with(|m| {
        m.translations += 1;
        m.leaves.get(&(asid, page)).map(|l| l.0)
    })?;
    Some(PhysAddr::new(frame_addr(index).as_u64() + (v - page)))
}

/// The frame and permissions of the 4 KiB leaf at `va`, as the paging
/// manager `page_in_asid` answers them.
pub fn page_in_asid(asid: u32, va: VirtAddr) -> Option<(PhysAddr, PagePermissions)> {
    let v = va.as_u64();
    let (index, perms) = with(|m| m.leaves.get(&(asid, v & !(PAGE as u64 - 1))).copied())?;
    Some((frame_addr(index), perms))
}

fn with<R>(f: impl FnOnce(&mut Machine) -> R) -> R {
    MACHINE.with(|m| f(m.borrow_mut().as_mut().expect("phys::boot first")))
}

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
