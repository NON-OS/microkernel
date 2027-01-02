// NONOS Operating System (AGPL-3.0-or-later)
//! The order of a start: a CPU is held to the index it was started as, and
//! each step is said in the source where what it names is done.

use std::fs;

use crate::arch::aarch64::boot::multicore::online_cpu_count;
use crate::bring_up_tests::boot;
use crate::cores::{of, Answer};
use crate::start_record_tests::said;

#[test]
fn a_cpu_that_reads_the_id_of_another_never_takes_its_place() {
    let _turn = boot(0x0, &[(0x3, Answer::Another), (0x1_0103, Answer::Another)]);
    assert_eq!(online_cpu_count(), 8);
    of(0x1, |core| assert!(core.registered.is_some() && core.block == Some(1)));
    let mut out = said();
    out.retain(|line| line.contains("left out"));
    out.sort();
    let why = "is left out: the id it reads at EL1 is that of another CPU";
    assert_eq!(out, [3, 9].map(|n| format!("[SMP] cpu {n} (affinity 0x1) {why}")));
}

#[test]
fn each_step_is_said_once_what_it_names_is_done() {
    let read = |file: &str| fs::read_to_string(format!("../../src/arch/aarch64/{file}")).unwrap();
    let start = read("asm/start.S");
    let entry = &start[start.find("_aarch64_secondary_start:\n").unwrap()..];
    let order = [
        "START_SAY START_ENTERED",
        "ldr     x0, [x13, #START_STACK]",
        "START_SAY START_STACKED",
        "msr     vbar_el2, x14",
        "drop_from_el2",
        "msr     vbar_el1, x14",
        "START_SAY START_DROPPED",
        "mov     sp, x0",
        "MMU_ON_FROM_CONTEXT\n",
        "START_SAY START_MMU_ON",
        "str     xzr, [sp, #-16]",
        "msr     vbar_el1, x1",
        "ldr     x0, [x13, #START_INDEX]",
        "br      x16",
    ];
    let mut from = 0;
    for line in order {
        from += entry[from..].find(line).unwrap_or_else(|| panic!("{line} out of order"));
    }
    let spin = read("asm/spin_table_start.S");
    let find = spin.find("    START_FIND_RECORD").unwrap();
    assert!(find < spin.find("b       _aarch64_secondary_start").unwrap());
    let rust = read("boot/multicore/ap_entry.rs");
    let at = |what: &str| rust.find(what).unwrap_or_else(|| panic!("{what}"));
    assert!(at("reached(started_as, Step::Rust);") < at("roster::index_of("));
    assert!(at("install_preemption_tick()") < at("reached(index, Step::Interrupts);"));
    assert!(at("reached(index, Step::Interrupts);") < at("ROLL.check_in("));
}
