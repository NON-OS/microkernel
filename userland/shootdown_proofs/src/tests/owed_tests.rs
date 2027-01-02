// NONOS Operating System (AGPL-3.0-or-later)
//! What a mapping change asks of this CPU and of the others, on a machine
//! whose invalidation reaches every CPU and on one whose does not.

use crate::memory::addr::VirtAddr;
use crate::memory::paging::error::PagingError;
use crate::memory::paging::manager::core::OTHER;
use crate::memory::paging::manager::mapping::tables::{entry, set};
use crate::memory::paging::manager::{map, unmap};
use crate::memory::paging::tlb::{did, Did, EVERY_CPU, LOG};
use crate::smp::{percpu::RUNNING, ONLINE};

const USER: u64 = 0x40_3000;
const KERNEL: u64 = 0xFFFF_8000_0040_3000;
const OLD: u64 = 0x5000 | 1;
const NEW: u64 = 0x6000 | 1;
/// Where the api lets the manager lock go.
const UNLOCKED: Did = Did::All;

fn unlock() {
    did(UNLOCKED);
}

fn done() -> Vec<Did> {
    LOG.take()
}

/// Each page, the space named to the call, and the space its round is for.
fn pages() -> [(VirtAddr, Option<u32>, u32); 4] {
    let (user, kernel) = (VirtAddr::new(USER), VirtAddr::new(KERNEL));
    [(user, None, RUNNING), (user, Some(OTHER), OTHER), (kernel, None, 0), (kernel, Some(OTHER), 0)]
}

#[test]
fn a_page_mapped_where_none_was_asks_this_cpu_alone() {
    for every in [true, false] {
        EVERY_CPU.set(every);
        for (va, asid, _) in pages() {
            // Every bit but the one the hardware looks at.
            set(va, !1);
            map(asid, va, NEW & !1, unlock).unwrap();
            assert_eq!(done(), [Did::Here(va.as_u64(), NEW), UNLOCKED]);
        }
    }
}

#[test]
fn a_valid_entry_replaced_is_dropped_on_every_cpu() {
    for (va, asid, space) in pages() {
        let (at, round) = (va.as_u64(), Did::Round(va.as_u64(), 1, space));
        EVERY_CPU.set(true);
        set(va, OLD);
        map(asid, va, NEW & !1, unlock).unwrap();
        assert_eq!(done(), [Did::Page(at, NEW), UNLOCKED, round]);
        EVERY_CPU.set(false);
        set(va, OLD);
        map(asid, va, NEW & !1, unlock).unwrap();
        assert_eq!(done(), [Did::Page(at, NEW), UNLOCKED, Did::Page(at, NEW), round]);
    }
}

/// An entry is absent for the next taker of the lock only once every CPU has
/// dropped it: cleared, then invalidated everywhere, then the lock let go.
#[test]
fn an_entry_reads_as_absent_only_once_every_cpu_dropped_it() {
    EVERY_CPU.set(true);
    for (va, asid, space) in pages() {
        set(va, OLD);
        assert_eq!(unmap(asid, va, unlock), Ok(OLD & !1));
        assert_eq!(entry(va), 0);
        let round = Did::Round(va.as_u64(), 1, space);
        assert_eq!(done(), [Did::Page(va.as_u64(), 0), UNLOCKED, round]);
    }
}

#[test]
fn an_unmap_that_reaches_this_cpu_alone_still_asks_the_others() {
    EVERY_CPU.set(false);
    for (va, asid, space) in pages() {
        set(va, OLD);
        unmap(asid, va, unlock).unwrap();
        let log = done();
        assert_eq!(
            log[log.len() - 2..],
            [Did::Page(va.as_u64(), 0), Did::Round(va.as_u64(), 1, space)]
        );
    }
}

#[test]
fn a_refused_change_and_a_lone_cpu_ask_nobody() {
    EVERY_CPU.set(true);
    let va = VirtAddr::new(USER);
    set(va, 0);
    assert_eq!(unmap(None, va, unlock), Err(PagingError::PtNotPresent));
    assert_eq!(done(), []);
    ONLINE.set(1);
    set(va, OLD);
    unmap(None, va, unlock).unwrap();
    assert_eq!(done(), [Did::Page(USER, 0), UNLOCKED]);
}
