// NONOS Operating System (AGPL-3.0-or-later)
//! What the boot CPU says of a CPU that never checked in: the last word it
//! left in its start record, written here as the assembly writes it, at the
//! offsets of `start_step.h`.

use std::fs;

use crate::arch::aarch64::boot::multicore::record::{
    last, leave_stray, prepare, reached, say_last_step, say_stray, took_release,
};
use crate::arch::aarch64::boot::multicore::start_step::{Fault, Step};
use crate::bring_up_tests::quiet;
use crate::sys::serial::SAID;

const HEADER: &str = "../../src/arch/aarch64/asm/start_step.h";

/// A number of `start_step.h`.
fn number(name: &str) -> u64 {
    let header = fs::read_to_string(HEADER).unwrap();
    let line = header.lines().find(|l| l.split_whitespace().nth(1) == Some(name)).expect(name);
    line.split_whitespace().nth(2).unwrap().parse().unwrap()
}

/// The word at `offset` of `record`, as the starting CPU writes it.
fn write(record: u64, offset: &str, value: u64) {
    // SAFETY: `record` is a start record of this program, made of atomics,
    // and the offset lies inside it: `the_assembly_and_the_record_agree`.
    unsafe { ((record + number(offset)) as *mut u64).write_volatile(value) };
}

pub(crate) fn said() -> Vec<String> {
    core::mem::take(&mut SAID.lock().unwrap())
}

#[test]
fn the_assembly_and_the_record_agree() {
    let _turn = quiet();
    let (one, two) = (prepare(13, 0x77, 0xabc0, 0).unwrap(), prepare(14, 0x78, 0xdef0, 0).unwrap());
    assert_eq!(two - one, number("START_RECORD_SIZE"));
    assert!(one.is_multiple_of(128), "a record shares its line");
    // SAFETY: the offset lies in the record `one`, atomics that never go.
    let word = |offset: u64| unsafe { ((one + offset) as *const u64).read_volatile() };
    let given = [0, number("START_STACK"), number("START_INDEX")].map(word);
    assert_eq!(given, [0x77, 0xabc0, 13]);
    for (name, step) in [
        ("START_ENTERED", Step::Entered),
        ("START_STACKED", Step::Stacked),
        ("START_DROPPED", Step::Dropped),
        ("START_MMU_ON", Step::MmuOn),
    ] {
        write(one, "START_STEP", number(name));
        assert_eq!(last(13).0, Some(step));
    }
    write(one, "START_LEVEL", 2);
    for (i, value) in [0x11, 0x22, 0x33].into_iter().enumerate() {
        // SAFETY: the words lie in the record `one`, atomics that never go.
        unsafe { ((one + number("START_ESR")) as *mut u64).add(i).write_volatile(value) };
    }
    assert_eq!(last(13).1, Some(Fault { level: 2, esr: 0x11, elr: 0x22, far: 0x33 }));
    assert_eq!(number("START_FAR"), number("START_ESR") + 16);
    assert_eq!(last(14), (None, None), "the words of another CPU");
    // The kernel itself keeps one for every CPU; this model has fewer.
    let sizes = fs::read_to_string("../../src/arch/aarch64/boot/stack/state.rs").unwrap();
    assert!(sizes.contains(&format!("MAX_CPUS: usize = {};", number("START_RECORDS"))));
}

#[test]
fn the_last_step_of_a_silent_cpu_is_said_in_words() {
    let _turn = quiet();
    let record = prepare(12, 0x5, 0x1000, 0).unwrap();
    say_last_step(12);
    assert_eq!(said(), ["[SMP] cpu 12 last step: none"]);
    for (step, text) in Step::ALL.into_iter().zip([
        "kernel entry",
        "stack found",
        "EL1",
        "MMU on",
        "Rust on its stack",
        "interrupts set up",
    ]) {
        reached(12, step);
        say_last_step(12);
        assert_eq!(said(), [format!("[SMP] cpu 12 last step: {text}")]);
    }
    write(record, "START_LEVEL", 1);
    write(record, "START_ESR", 0x9600_0046);
    write(record, "START_FAR", 0xff0);
    say_last_step(12);
    let fault = "; exception at EL1 ESR 0x96000046 ELR 0x0 FAR 0xff0";
    assert_eq!(said(), [format!("[SMP] cpu 12 last step: interrupts set up{fault}")]);
    // A word no CPU writes is no step, and a CPU past the table has none.
    write(record, "START_STEP", 99);
    assert_eq!(last(12).0, None);
    assert_eq!(last(usize::MAX), (None, None));
    assert!(prepare(usize::MAX, 0, 0, 0).is_none());
}

#[test]
fn a_cpu_that_took_its_release_and_ran_nothing_is_told_apart() {
    let _turn = quiet();
    let mut word = 0x4000_0000u64;
    let at = &raw mut word;
    prepare(11, 0x6, 0x1000, at as u64).unwrap();
    assert!(!took_release(11), "the word still holds the entry");
    // SAFETY: `at` is the word above, which lives to the end of the test.
    unsafe { at.write_volatile(0) };
    say_last_step(11);
    assert_eq!(said(), ["[SMP] cpu 11 last step: none, but it took its release"]);
    reached(11, Step::Entered);
    say_last_step(11);
    assert_eq!(said(), ["[SMP] cpu 11 last step: kernel entry"]);
    prepare(11, 0x6, 0x1000, 0).unwrap();
    assert!(!took_release(11), "PSCI gives no word to take");
}

#[test]
fn a_cpu_outside_the_roster_leaves_the_affinity_it_read() {
    let _turn = quiet();
    say_stray();
    assert_eq!(said(), [""; 0]);
    leave_stray(0);
    say_stray();
    assert_eq!(said(), ["[SMP] a CPU read affinity 0x0, which no CPU of the roster has"]);
}
