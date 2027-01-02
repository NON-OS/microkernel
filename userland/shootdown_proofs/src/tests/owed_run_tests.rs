// NONOS Operating System (AGPL-3.0-or-later)
//! What a run of pages asks: one round, after every page of it has been
//! dropped.

use crate::memory::addr::VirtAddr;
use crate::memory::paging::manager::mapping::tables::set;
use crate::memory::paging::manager::shootdown::{
    flush_tlb_all_smp, flush_tlb_one_smp, flush_tlb_range_smp,
};
use crate::memory::paging::manager::unmap_run;
use crate::memory::paging::tlb::{Did, EVERY_CPU, LOG};
use crate::smp::percpu::RUNNING;

const START: u64 = 0x40_0000;

fn page(i: u64) -> VirtAddr {
    VirtAddr::new(START + i * 4096)
}

#[test]
fn a_run_unmapped_owes_one_round_after_its_last_page() {
    EVERY_CPU.set(true);
    for (count, round) in [
        (1, Did::Round(START, 1, RUNNING)),
        (32, Did::Round(START, 32, RUNNING)),
        (33, Did::Round(0, 0, RUNNING)),
    ] {
        (0..count).for_each(|i| set(page(i), 0x5001));
        unmap_run(page(0), count as usize);
        let log = LOG.take();
        assert_eq!(log.len() as u64, count + 1);
        for (i, did) in (0..count).zip(&log) {
            assert_eq!(*did, Did::Page(page(i).as_u64(), 0));
        }
        assert_eq!(log[log.len() - 1], round);
    }
}

/// A target may do no more than answer where one invalidation reaches every
/// CPU, so each way to start a round must have made its own before it asks.
#[test]
fn every_round_is_asked_for_after_the_invalidation_it_is_about() {
    for every in [true, false] {
        EVERY_CPU.set(every);
        flush_tlb_one_smp(page(0), 3);
        assert_eq!(LOG.take(), [Did::Page(START, 0), Did::Round(START, 1, 3)]);
        flush_tlb_range_smp(page(0), 2, 3);
        let second = Did::Page(START + 4096, 0);
        assert_eq!(LOG.take(), [Did::Page(START, 0), second, Did::Round(START, 2, 3)]);
        flush_tlb_range_smp(page(0), 33, 3);
        assert_eq!(LOG.take(), [Did::All, Did::Round(0, 0, 3)]);
        flush_tlb_all_smp(3);
        assert_eq!(LOG.take(), [Did::All, Did::Round(0, 0, 3)]);
    }
}
