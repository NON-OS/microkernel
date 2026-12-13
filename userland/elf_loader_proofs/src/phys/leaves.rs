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

/// The span noted, as the paging manager `note_relro_in_asid` keeps it: a
/// second note widens it to hold both. False, nothing noted, once
/// `refuse_relro` says the address space is gone.
pub fn note_relro_in_asid(asid: u32, start: u64, end: u64) -> bool {
    with(|m| {
        if m.relro_refused {
            return false;
        }
        let span =
            m.relro.get(&asid).map_or((start, end), |&(lo, hi)| (lo.min(start), hi.max(end)));
        m.relro.insert(asid, span);
        true
    })
}

/// The span noted for `asid`, as `relro_in_asid` answers it.
pub fn relro_in_asid(asid: u32) -> Option<(u64, u64)> {
    with(|m| m.relro.get(&asid).copied())
}

/// From here on a note is refused, as for an address space no longer there.
pub fn refuse_relro() {
    with(|m| m.relro_refused = true);
}
