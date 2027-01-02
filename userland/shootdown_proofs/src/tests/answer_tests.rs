// NONOS Operating System (AGPL-3.0-or-later)
//! What a target does for a round before it acknowledges it, by the handler
//! of the kernel. One test, since the request is one for the machine.

use std::sync::atomic::Ordering::SeqCst;

use crate::memory::paging::manager::shootdown::request::{REQ_PAGES, REQ_PENDING_ACKS, REQ_VA};
use crate::memory::paging::manager::shootdown::{handle_shootdown_ipi, shootdown_in_flight};
use crate::memory::paging::tlb::{Did, EVERY_CPU, LOG};
use crate::smp::percpu::TARGET;

const AT: u64 = 0x40_0000;

/// Two acknowledgements are owed, one of them by this CPU.
fn answer(pages: u32) -> Vec<Did> {
    REQ_VA.store(AT, SeqCst);
    REQ_PAGES.store(pages, SeqCst);
    REQ_PENDING_ACKS.store(2, SeqCst);
    TARGET.tlb_flush_pending.store(1, SeqCst);
    assert!(handle_shootdown_ipi());
    assert!(shootdown_in_flight());
    assert_eq!(REQ_PENDING_ACKS.load(SeqCst), 1);
    // Asked again, it has nothing to answer.
    assert!(!handle_shootdown_ipi());
    assert_eq!(REQ_PENDING_ACKS.load(SeqCst), 1);
    LOG.take()
}

#[test]
fn a_target_synchronizes_then_acknowledges_or_drops_it_itself() {
    EVERY_CPU.set(true);
    for pages in [0, 1, 32] {
        assert_eq!(answer(pages), [Did::Synced(2)]);
    }
    EVERY_CPU.set(false);
    assert_eq!(answer(0), [Did::All]);
    assert_eq!(answer(2), [Did::Page(AT, 0), Did::Page(AT + 4096, 0)]);
}
