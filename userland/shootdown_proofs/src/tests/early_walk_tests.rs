// NONOS Operating System (AGPL-3.0-or-later)
//! A kernel access that faulted before the CPU saw a page that is mapped: the
//! kernel file over `walker`.

use crate::arch::aarch64::exceptions::{is_over, ExceptionFrame};
use crate::smp::MAX_CPUS;
use crate::walker::{asked, Asked, Page, CPU, NAMED, NOW_US, PAGE};

const VA: u64 = 0xFFFF_FF50_0000_1000;
const ELR: u64 = 0xFFFF_FFFF_8000_4000;
const LOAD: u64 = 0x25 << 26 | 0x07;
const STORE: u64 = LOAD | 1 << 6;
/// Times an instruction is sent back for one address, and the time after
/// which that starts again.
const MOST: usize = 8;
const GAP_US: u64 = 10_000;

fn fault(esr: u64, far: u64) -> bool {
    is_over(&ExceptionFrame { esr, far, elr: ELR })
}

/// Goes back from this fault until it is refused, at most 100 times.
fn goes_back(far: u64, elr: u64) -> usize {
    (0..100).take_while(|_| is_over(&ExceptionFrame { esr: LOAD, far, elr })).count()
}

#[test]
fn a_page_that_is_there_now_ends_the_fault_at_every_level() {
    for level in 0..4 {
        assert!(fault(0x25 << 26 | 0x04 | level, VA), "level {level}");
        assert_eq!(asked(), [Asked::Barrier, Asked::Read(VA)]);
    }
}

#[test]
fn the_walker_is_asked_for_the_access_that_was_made() {
    PAGE.set(Page::ReadOnly);
    assert!(!fault(STORE, VA), "a store to a page that is only read");
    assert_eq!(asked(), [Asked::Barrier, Asked::Write(VA)]);
    assert!(fault(LOAD, VA));
    assert!(fault(STORE | 1 << 8, VA), "cache maintenance needs to read");
    PAGE.set(Page::Writable);
    assert!(fault(STORE, VA));
}

#[test]
fn an_address_nothing_maps_is_a_kernel_fault() {
    PAGE.set(Page::Absent);
    assert!(!fault(LOAD, VA) && !fault(STORE, VA));
}

#[test]
fn no_other_exception_asks_the_walker() {
    let other = [
        ("a permission fault", LOAD | 0x08, VA),
        ("an access flag fault", LOAD & !0x3f | 0x0b, VA),
        ("an address size fault", LOAD & !0x3f | 0x03, VA),
        ("an external abort", LOAD & !0x3f | 0x10, VA),
        ("a TLB conflict", LOAD & !0x3f | 0x30, VA),
        ("a fault on the walk itself", LOAD & !0x3f | 0x17, VA),
        ("an instruction abort", 0x21 << 26 | 0x07, VA),
        ("an abort of EL0", 0x24 << 26 | 0x07, VA),
        ("no address", LOAD | 1 << 10, VA),
        ("an address of a process", LOAD, 0x0000_7FFF_FFFF_F000),
        ("below the kernel", LOAD, 0xFFFF_7FFF_FFFF_FFF8),
        ("address zero", LOAD, 0),
    ];
    for (what, esr, far) in other {
        assert!(!fault(esr, far), "{what}");
        assert!(asked().is_empty(), "{what}");
    }
    assert!(fault(LOAD, 0xFFFF_8000_0000_0000), "the first address of the kernel");
}

#[test]
fn a_walk_the_access_never_agrees_with_ends() {
    assert_eq!(goes_back(VA, ELR), MOST);
}

#[test]
fn another_address_or_instruction_or_time_starts_again() {
    for next in [(VA + 8, ELR), (VA, ELR + 4)] {
        for _ in 0..MOST {
            assert!(fault(LOAD, VA));
        }
        assert_eq!(goes_back(next.0, next.1), MOST);
    }
    for (later, left) in [(GAP_US - 1, 0), (GAP_US, MOST)] {
        NOW_US.set(NOW_US.get() + GAP_US);
        for _ in 0..MOST {
            assert!(fault(LOAD, VA));
        }
        NOW_US.set(NOW_US.get() + later);
        assert_eq!(goes_back(VA, ELR), left, "{later} us later");
    }
}

#[test]
fn each_cpu_counts_its_own() {
    for cpu in 0..NAMED {
        CPU.set(cpu);
        for _ in 0..MOST {
            assert!(fault(LOAD, VA), "cpu {cpu}");
        }
    }
    CPU.set(0);
    assert!(!fault(LOAD, VA));
    CPU.set(MAX_CPUS);
    assert!(!fault(LOAD, VA), "a cpu with no count has no limit");
}

#[test]
fn the_kernel_asks_before_it_gives_the_fault_up() {
    let sync = include_str!("../../../../src/arch/aarch64/exceptions/handlers/sync.rs");
    let from = sync.find("fn aarch64_exc_sync_current").unwrap();
    let body = &sync[from..from + sync[from..].find("\n}").unwrap()];
    let (asks, delivers) = (body.find("early_walk::is_over(frame)"), body.find("deliver(frame)"));
    assert!(asks.unwrap() < delivers.unwrap());
}
