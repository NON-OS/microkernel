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

//! Timer bring-up: `init_boot_time` records the boot TSC, `init`
//! calibrates the TSC frequency, configures the HPET when its base checks
//! out, clears pending timers and marks the timer initialized.

use core::sync::atomic::Ordering;

use super::hpet::{configure_hpet_for_timing, detect_hpet, is_valid_hpet_base};
use super::state::{ACTIVE_TIMERS, BOOT_TIME, HPET_BASE, TIMER_INITIALIZED, TSC_FREQUENCY};
use super::tsc::rdtsc;

pub fn init_boot_time() {
    if BOOT_TIME.load(Ordering::Relaxed) == 0 {
        BOOT_TIME.store(rdtsc(), Ordering::SeqCst);
    }
}

pub fn init() {
    init_boot_time();
    // The kernel clock's rate when it has one, so the PIT is not run twice;
    // a 0 left here is not used as a rate (rate.rs).
    let own = match crate::sys::timer::tsc::tsc_frequency() {
        0 => calibrate_tsc_frequency(),
        hz => hz,
    };
    TSC_FREQUENCY.store(own, Ordering::SeqCst);
    let tsc_freq = super::tsc::tsc_rate();
    if let Some(hpet_base) = detect_hpet() {
        // Configure timing off the HPET only once it answers like one at that
        // base, so a stale or wrong table entry falls back to the TSC.
        if is_valid_hpet_base(hpet_base) {
            HPET_BASE.store(hpet_base, Ordering::SeqCst);
            // SAFETY: is_valid_hpet_base checked it is the block detect_hpet mapped.
            unsafe { configure_hpet_for_timing(hpet_base) };
        }
    }
    ACTIVE_TIMERS.lock().clear();
    TIMER_INITIALIZED.store(true, Ordering::SeqCst);
    say_rate(tsc_freq);
    if let Some(logger) = crate::log::logger::try_get_logger() {
        if let Some(log_mgr) = logger.lock().as_mut() {
            log_mgr.log(
                crate::log::nonos_logger::Severity::Info,
                &alloc::format!("[TIMER] Initialized with TSC frequency: {} Hz", tsc_freq),
            );
        }
    }
}

/// The rate CPUID enumerates, else a bounded PIT measurement, else 0, which
/// the conversions never divide by (rate.rs). A PIT
/// loop that spins on OUT2 with no timeout hangs for ever on a laptop whose
/// 8254 is gated off, so the measurement is bounded.
fn calibrate_tsc_frequency() -> u64 {
    if let Some(hz) = crate::arch::x86_64::time::tsc::get_cpuid_frequency() {
        return hz;
    }
    crate::arch::x86_64::time::tsc::calibrate_with_pit().map(|(hz, _)| hz).unwrap_or(0)
}

/// `[TIMER] TSC 2995 MHz, invariant`: the rate the timer converts by, and
/// whether the TSC keeps that rate as the core changes frequency (CPUID
/// 80000007h EDX bit 8). The TSC is the kernel's only clock, so a part
/// without it may drift, and the line says so.
fn say_rate(hz: u64) {
    let invariant = crate::arch::x86_64::time::tsc::detect_features().invariant_tsc;
    let mut l = crate::sys::serial::Line::new();
    l.str(b"[TIMER] TSC ").dec(hz / 1_000_000).str(b" MHz, ");
    l.str(if invariant { b"invariant" } else { b"not invariant: the clock may drift" }).end();
}
