// NONOS Operating System (AGPL-3.0-or-later)
use crate::memory::addr::VirtAddr;
use crate::memory::paging::tlb::{did, Did};

pub(super) fn broadcast(va: VirtAddr, page_count: u32, asid: u32) {
    did(Did::Round(va.as_u64(), page_count, asid));
}
