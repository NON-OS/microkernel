// NONOS Operating System (AGPL-3.0-or-later)
pub const ASID_KERNEL: u32 = 0;

mod broadcast;
#[path = "../../../../../../../src/memory/paging/manager/shootdown/flush.rs"]
mod flush;
#[path = "../../../../../../../src/memory/paging/manager/shootdown/handle.rs"]
mod handle;
#[path = "../../../../../../../src/memory/paging/manager/shootdown/owing.rs"]
mod owing;
pub mod request;

pub(super) use flush::ask_range_smp;
pub use flush::{flush_tlb_all_smp, flush_tlb_one_smp, flush_tlb_range_smp};

/// What the kernel says of the CPUs that owe the round in flight.
pub fn say_owing(line: &mut crate::sys::serial::Line) {
    owing::say(line);
}
pub use handle::{handle_shootdown_ipi, shootdown_in_flight};
