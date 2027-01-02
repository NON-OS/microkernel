// NONOS Operating System (AGPL-3.0-or-later)
//! What an access that ran again leaves behind: PAR_EL1 as it was, and a count
//! in the log. One test holds the counts, which all CPUs share.

use crate::arch::aarch64::exceptions::{is_over, say_run_again, ExceptionFrame};
use crate::sys::serial::SAID;
use crate::walker::{Page, CPU, NOW_US, PAGE, PAR};

const KERNEL: [(u64, u64); 2] = [(0x25, 0xFFFF_FF50_0000_1000), (0x25, 0xFFFF_FF50_0000_1008)];
const PLACES: [(u64, u64); 4] =
    [KERNEL[0], KERNEL[1], (0x24, 0x0040_0000_1000), (0x20, 0x0040_0000_1000)];
fn said_for(cpu: usize) -> Option<String> {
    say_run_again(false);
    let line = SAID.take().pop().unwrap();
    assert!(line.starts_with("[MMU] accesses run again after an early fault: "), "{line}");
    let name = format!("cpu{cpu}=");
    line.split(' ').find_map(|word| word.strip_prefix(&name).map(str::to_string))
}

fn fault(class: u64, write: bool, far: u64) -> bool {
    is_over(&ExceptionFrame { esr: class << 26 | u64::from(write) << 6 | 0x07, far, elr: 4 })
}

#[test]
fn a_walk_the_exception_came_in_between_keeps_its_answer() {
    const ANSWER: u64 = 0xFF00_0008_0123_4B80;
    for page in [Page::Writable, Page::ReadOnly, Page::Absent] {
        PAGE.set(page);
        for (class, far) in PLACES {
            for write in [false, true] {
                PAR.set(ANSWER);
                fault(class, write, far);
                assert_eq!(PAR.get(), ANSWER, "{page:?} {class:#x} write {write}");
            }
        }
    }
}

#[test]
fn faults_that_come_back_slowly_are_not_one_that_never_ends() {
    for nth in 0..100 {
        assert!(fault(0x25, false, KERNEL[0].1), "the fault {nth}, 9 ms after the last");
        NOW_US.set(NOW_US.get() + 9_000);
    }
}

#[test]
fn each_access_that_ran_again_is_counted_and_said() {
    let (first, second) = (CPU.get(), CPU.get() + 1_000_000);
    assert_eq!(said_for(first), None, "a cpu with none is left out");
    for _ in 0..3 {
        assert!(fault(0x25, false, KERNEL[0].1));
    }
    PAGE.set(Page::Absent);
    assert!(!fault(0x25, false, KERNEL[1].1));
    PAGE.set(Page::Writable);
    assert_eq!(said_for(first).as_deref(), Some("3"), "one that did not run again is not counted");
    CPU.set(second);
    assert!(!fault(0x25, false, KERNEL[0].1), "no cpu with this number");
    CPU.set(first);
    assert!(fault(0x25, false, KERNEL[1].1));
    say_run_again(true);
    assert_eq!(SAID.take().len(), 1, "more than were said");
}

#[test]
fn the_tick_says_the_count_after_a_second_and_then_when_it_has_grown() {
    let tick = include_str!("../../../../src/arch/aarch64/timer/preemption/handler.rs");
    let at = |what: &str| tick.find(what).unwrap();
    assert!(at("if !counts") < at("say_run_again(false)"), "the boot CPU alone");
    assert!(at("100 => {") < at("say_run_again(false)"));
    assert!(tick.contains("ticks if ticks % TICKS_PER_MINUTE == 0 => say_run_again(true)"));
}

#[test]
fn a_question_to_the_walker_sees_a_page_mapped_just_before() {
    let stage = include_str!("../../../../src/arch/aarch64/mmu/translation/stage.rs");
    let body = &stage[stage.find("fn translate(").unwrap()..];
    assert!(body.find("instruction_barrier();").unwrap() < body.find("\"at s1e").unwrap());
}
