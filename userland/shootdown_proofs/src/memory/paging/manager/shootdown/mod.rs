// NONOS Operating System (AGPL-3.0-or-later)
pub const ASID_KERNEL: u32 = 0;

mod broadcast;
#[path = "../../../../../../../src/memory/paging/manager/shootdown/flush.rs"]
mod flush;

pub(super) use flush::ask_range_smp;
pub use flush::{flush_tlb_all_smp, flush_tlb_one_smp, flush_tlb_range_smp};
