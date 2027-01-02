// NONOS Operating System (AGPL-3.0-or-later)
//! The one last-level table every walk ends at.

use std::cell::RefCell;

use crate::memory::addr::{PhysAddr, VirtAddr};
use crate::memory::paging::constants::pt_index;
use crate::memory::paging::error::{PagingError, PagingResult};

thread_local! {
    static TABLE: RefCell<[u64; 512]> = const { RefCell::new([0; 512]) };
}

pub struct Direct;

/// # Safety
/// As the one of the kernel; this one walks nothing.
pub unsafe fn direct() -> Direct {
    Direct
}

pub fn last_at(
    _: &mut Direct,
    _root: PhysAddr,
    _va: u64,
    _grow: bool,
    _block: PagingError,
) -> PagingResult<*mut [u64; 512]> {
    Ok(TABLE.with(RefCell::as_ptr))
}

/// What the entry of `va` holds now.
pub fn entry(va: VirtAddr) -> u64 {
    // SAFETY: the table of this thread, read by it alone; a walker above may
    // hold a reference to it no longer once it has asked for a flush.
    unsafe { (*TABLE.with(RefCell::as_ptr))[pt_index(va.as_u64())] }
}

pub fn set(va: VirtAddr, value: u64) {
    TABLE.with_borrow_mut(|t| t[pt_index(va.as_u64())] = value);
}
