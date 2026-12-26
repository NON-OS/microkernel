// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The x86_64 timer converts by one rate that is never 0: the kernel clock's
//! (CPUID, the PIT, the ACPI PM timer), else its own measure, else a ceiling
//! above every TSC, so a busy-wait never ends early for want of a rate. Its
//! conversions run in 128 bits and saturate, its clock takes no guess of its
//! own, its waits add and multiply without overflow, and its init runs the
//! PIT only when the kernel clock has no rate.

use super::rate::{pick, scale, CEILING_HZ};

const TSC: &str = include_str!("../../../../src/arch/x86_64/time/timer/tsc.rs");
const TIME: &str = include_str!("../../../../src/arch/x86_64/time/timer/time.rs");
const SLEEP: &str = include_str!("../../../../src/arch/x86_64/time/timer/sleep.rs");
const INIT: &str = include_str!("../../../../src/arch/x86_64/time/timer/init.rs");
const STATS: &str = include_str!("../../../../src/arch/x86_64/time/timer/stats.rs");

fn flat(s: &str) -> String {
    let code = s.lines().filter(|l| !l.trim_start().starts_with("//"));
    code.collect::<String>().chars().filter(|c| !c.is_whitespace()).collect()
}

#[test]
fn the_kernel_clock_wins_then_the_own_measure_then_the_ceiling() {
    assert_eq!(pick(3_000_000_000, 2_000_000_000), 3_000_000_000);
    assert_eq!(pick(0, 2_000_000_000), 2_000_000_000);
    assert_eq!(pick(0, 0), CEILING_HZ);
    const { assert!(CEILING_HZ >= 6_000_000_000, "above every x86 TSC") };
}

#[test]
fn a_wait_counted_at_the_ceiling_lasts_at_least_as_long_as_asked() {
    for true_hz in [1_000_000_000u64, 2_500_000_000, 5_800_000_000] {
        let ticks = scale(1_000_000, CEILING_HZ, 1_000_000_000);
        let lasts_ns = scale(ticks, 1_000_000_000, true_hz);
        assert!(lasts_ns >= 1_000_000, "{true_hz} Hz: {lasts_ns} ns for a 1 ms wait");
    }
}

#[test]
fn conversions_neither_overflow_nor_divide_by_zero() {
    let hz = 3_000_000_000;
    assert_eq!(scale(60 * 1_000_000_000, hz, 1_000_000_000), 180_000_000_000, "a minute");
    assert_eq!(scale(hz * 3600 * 24 * 365, 1_000_000_000, hz), 3600 * 24 * 365 * 1_000_000_000);
    assert_eq!(scale(u64::MAX, u64::MAX, 1), u64::MAX, "saturates");
    assert_eq!(scale(5, 7, 0), 0);
}

#[test]
fn the_timer_converts_by_the_one_rate_and_takes_no_guess() {
    let tsc = flat(TSC);
    assert!(tsc.contains(
        "pick(crate::sys::timer::tsc::tsc_frequency(),TSC_FREQUENCY.load(Ordering::Relaxed))"
    ));
    assert!(tsc.contains("scale(tsc_ticks,1_000_000_000,tsc_rate())"));
    assert!(tsc.contains("scale(nanoseconds,tsc_rate(),1_000_000_000)"));
    assert!(!tsc.contains("*1_000_000_000)/freq"), "no 64-bit product");
    let time = flat(TIME);
    assert!(time.contains("super::tsc::tsc_to_ns(current_tsc.saturating_sub(boot_tsc))"));
    assert!(!time.contains("2_500_000_000"), "no guess of its own");
    assert!(flat(STATS).contains("tsc_frequency:super::tsc::tsc_rate(),"));
}

#[test]
fn waits_saturate_and_init_runs_the_pit_only_without_a_clock_rate() {
    let sleep = flat(SLEEP);
    assert!(sleep.contains("start_tsc.saturating_add(target_ticks)"));
    assert!(sleep.contains("microseconds.saturating_mul(1000)"));
    assert!(sleep.contains("milliseconds.saturating_mul(1_000_000)"));
    let init = flat(INIT);
    assert!(init.contains("letown=matchcrate::sys::timer::tsc::tsc_frequency(){0=>calibrate_tsc_frequency(),hz=>hz,};"));
    assert!(init.contains("lettsc_freq=super::tsc::tsc_rate();"));
}

#[test]
fn the_boot_line_says_the_rate_and_whether_the_tsc_is_invariant() {
    let init = flat(INIT);
    assert!(init.contains("TIMER_INITIALIZED.store(true,Ordering::SeqCst);say_rate(tsc_freq);"));
    assert!(init.contains("crate::arch::x86_64::time::tsc::detect_features().invariant_tsc;"));
    let features = flat(include_str!("../../../../src/arch/x86_64/time/tsc/features.rs"));
    assert!(features.contains("cpuid(0x80000007,0)"));
    assert!(features.contains("invariant_tsc:(edx_ext7&(1<<8))!=0,"));
}
