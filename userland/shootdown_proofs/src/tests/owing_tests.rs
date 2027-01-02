// NONOS Operating System (AGPL-3.0-or-later)
//! A round that is slow or timed out names the CPUs it waits for, and
//! where there is no NMI the line of the timeout names the one that asked too.

use std::sync::atomic::Ordering::SeqCst;

use crate::memory::paging::manager::shootdown::say_owing;
use crate::smp::percpu::MARKS;
use crate::smp::ONLINE;
use crate::sys::serial::{Line, SAID};

fn said() -> String {
    let mut line = Line::new();
    say_owing(&mut line);
    line.end();
    SAID.with_borrow_mut(|said| said.pop().unwrap())
}

#[test]
fn the_cpus_that_owe_the_round_are_named_and_no_other() {
    ONLINE.set(10);
    assert_eq!(said(), " owing cpu=none");
    // The last one is marked and not online: no round waits for it.
    for cpu in [3, 9, 10] {
        MARKS[cpu].tlb_flush_pending.store(1, SeqCst);
    }
    assert_eq!(said(), " owing cpu=3,9");
    MARKS[3].tlb_flush_pending.store(0, SeqCst);
    assert_eq!(said(), " owing cpu=9");
}

#[test]
fn the_line_of_a_timeout_names_both_sides_where_there_is_no_nmi() {
    let slow = include_str!("../../../../src/memory/paging/manager/shootdown/slow.rs");
    let fatal = &slow[slow.find("fn fail_timed_out").unwrap()..];
    let line = &fatal[..fatal.find("line.end();").unwrap()];
    let without = line.find("if !crate::arch::interrupt_controller::HAS_NMI {").unwrap();
    let nmi = include_str!("../../../../src/arch/interrupt_controller/nmi.rs");
    assert!(nmi.contains("const HAS_NMI: bool = cfg!(target_arch = \"x86_64\");"));
    let asked = line.find("b\" asked by cpu=\").dec(crate::smp::cpu_id() as u64);").unwrap();
    let owing = line.find("super::owing::say(&mut line);").unwrap();
    assert!(without < asked && asked < owing);
}
