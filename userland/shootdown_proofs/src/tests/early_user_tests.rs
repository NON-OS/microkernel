// NONOS Operating System (AGPL-3.0-or-later)
//! An access of EL0 that faulted on a page another thread had just mapped.

use crate::arch::aarch64::exceptions::{is_over, ExceptionFrame};
use crate::walker::{asked, Asked, Page, NOW_US, PAGE};

const VA: u64 = 0x0000_0040_0000_1000;
const ELR: u64 = 0x0000_0040_0020_0000;
const FETCH: u64 = 0x20 << 26 | 0x07;
const LOAD: u64 = 0x24 << 26 | 0x07;
const STORE: u64 = LOAD | 1 << 6;

fn fault(esr: u64, far: u64) -> bool {
    is_over(&ExceptionFrame { esr, far, elr: ELR })
}

#[test]
fn a_page_that_is_there_now_ends_the_fault_of_a_thread() {
    for level in 0..4 {
        NOW_US.set(NOW_US.get() + 10_000);
        for (esr, question) in [
            (FETCH & !3 | level, Asked::UserRead(VA)),
            (LOAD & !3 | level, Asked::UserRead(VA)),
            (STORE & !3 | level, Asked::UserWrite(VA)),
        ] {
            assert!(fault(esr, VA), "{question:?} at level {level}");
            assert_eq!(asked(), [Asked::Barrier, question]);
        }
    }
}

#[test]
fn a_page_that_is_missing_still_ends_the_process() {
    PAGE.set(Page::Absent);
    assert!(!fault(FETCH, VA) && !fault(LOAD, VA) && !fault(STORE, VA));
}

#[test]
fn what_the_page_allows_is_found_by_the_instruction() {
    PAGE.set(Page::ReadOnly);
    assert!(fault(STORE, VA), "runs again, and faults for permission");
    PAGE.set(Page::Closed);
    assert!(fault(FETCH, VA) && fault(LOAD, VA));
    assert_eq!(asked().len(), 6);
    for esr in [FETCH, LOAD, STORE] {
        assert!(!fault(esr | 0x08, VA), "a permission fault goes its way");
        assert!(!fault(esr | 1 << 10, VA), "no address");
    }
    assert!(asked().is_empty());
}

#[test]
fn no_process_learns_what_the_kernel_has_mapped() {
    for far in [0xFFFF_FF50_0000_1000, 0xFFFF_8000_0000_0000, 1 << 55, 0x00FF_FF50_0000_1000] {
        assert!(!fault(FETCH, far) && !fault(LOAD, far) && !fault(STORE, far), "{far:#x}");
        assert!(asked().is_empty(), "{far:#x}");
    }
    let tagged = 0xA5 << 56 | VA;
    assert!(fault(LOAD, tagged), "the top byte is the tag of the process");
    assert_eq!(asked(), [Asked::Barrier, Asked::UserRead(tagged)]);
}

#[test]
fn a_thread_is_sent_back_as_often_as_the_kernel() {
    assert_eq!((0..100).take_while(|_| fault(LOAD, VA)).count(), 8);
}

#[test]
fn the_walker_is_asked_before_the_fault_is_counted_or_given_up() {
    let sync = include_str!("../../../../src/arch/aarch64/exceptions/handlers/sync.rs");
    let from = sync.find("fn serve_lower").unwrap();
    let body = &sync[from..from + sync[from..].find("\n}").unwrap()];
    let at = |what: &str| body.find(what).unwrap();
    assert!(at("early_walk::is_over(frame)") < at("accounting::bump("));
    assert!(at("accounting::bump(") < at("\n    deliver(frame)"));
}
