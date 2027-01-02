// NONOS Operating System (AGPL-3.0-or-later)
//! The CPUs in the verdict of the census: one the kernel set out to run and
//! did not start turns it red; one left off on purpose does not.

use super::cpu_tally::{planned, with_cpus};
use super::rule::Tally;

const DEVICES: Tally = Tally { up: 6, absent: 5, missing: 0, held: 0 };

#[test]
fn a_listed_cpu_that_did_not_start_turns_the_census_red() {
    let t = with_cpus(DEVICES, false);
    assert_eq!(t, Tally { missing: 1, ..DEVICES });
    assert!(!t.green());
}

#[test]
fn the_cpus_all_up_are_one_row_up_and_green() {
    let t = with_cpus(DEVICES, true);
    assert_eq!(t, Tally { up: 7, ..DEVICES });
    assert!(t.green());
}

#[test]
fn a_cpu_kernel_setup_or_the_build_leaves_off_is_not_expected() {
    assert_eq!(planned(8, usize::MAX, true), 8);
    assert_eq!(planned(8, 2, true), 2);
    assert_eq!(planned(2, 8, true), 2);
    assert_eq!(planned(8, usize::MAX, false), 1);
}

#[test]
fn the_kernel_counts_the_cpus_wherever_it_says_or_asks_the_verdict() {
    let run = include_str!("../../../src/hardware/boot_census/run.rs");
    assert_eq!(run.matches("Tally::of(").count(), 1, "only in `tally`");
    assert!(run.contains("with_cpus(Tally::of(&c.rows), cpus_up(listed, planned, online))"));
}

#[test]
fn the_kernel_asks_both_reasons_a_cpu_is_left_off() {
    let run = include_str!("../../../src/hardware/boot_census/run.rs");
    assert!(run.contains("let (chosen, starts) = crate::arch::cpu_limits();"));
    assert!(run.contains("planned(crate::smp::cpu_count(), chosen, starts)"));
    let arch = include_str!("../../../src/arch/firmware_cpus.rs");
    let both = "(crate::boot::handoff::setup().cores(usize::MAX), cfg!(feature = \"nonos-smp\"))";
    assert!(arch.contains(both));
}
