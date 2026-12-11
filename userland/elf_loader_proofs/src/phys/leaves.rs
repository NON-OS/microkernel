// NONOS Operating System (AGPL-3.0-or-later)
//! The leaves of an address space: mapping, reading and translating them.

use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::types::PagePermissions;

use super::machine::{with, PAGE};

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
