// NONOS Operating System (AGPL-3.0-or-later)
//! On a low battery the background scan rests five minutes on the first
//! channel between sweeps; on the charger, charging, or above 20% it sweeps
//! back to back. Counted in sweeps over the uptime the shim's clock gives.

use super::super::channels::SCAN_CHANNELS;
use super::super::state::Scanner;
use crate::regs::Regs;
use nonos_libc::{battery_low, mk_uptime_ms, set_battery_state, LOW_BATTERY_REST_MS};

const PRESENT: i64 = 1 << 8;
const CHARGING: i64 = 1 << 9;
const AC_ONLINE: i64 = 1 << 11;
const AC_KNOWN: i64 = 1 << 12;

fn regs() -> Regs {
    let bytes = 0x1_0000usize;
    let base = Box::leak(vec![0u64; bytes / 8].into_boxed_slice()).as_mut_ptr() as u64;
    // SAFETY: `bytes` zeroed bytes leaked for the rest of the run.
    unsafe { Regs::new(base, bytes as u64) }
}

/// Sweeps the scanner completes over `ms` of uptime, a pass each 10 ms.
fn sweeps_over(s: &mut Scanner, r: &Regs, ms: i64) -> u32 {
    let (before, until) = (s.sweeps, mk_uptime_ms() + ms);
    while mk_uptime_ms() < until {
        s.advance(r);
        nonos_libc::mk_idle_ms(10);
    }
    s.sweeps - before
}

#[test]
fn the_rule_saves_only_on_a_reading_that_says_low() {
    assert!(battery_low(PRESENT | 19));
    assert!(battery_low(PRESENT | AC_KNOWN | 5), "the charger known out");
    assert!(!battery_low(PRESENT | 20), "20% is not under 20%");
    assert!(!battery_low(PRESENT | CHARGING | 5));
    assert!(!battery_low(PRESENT | AC_KNOWN | AC_ONLINE | 5));
    assert!(!battery_low(PRESENT | 0xFF), "a charge not read");
    assert!(!battery_low(5), "no battery present");
    assert!(!battery_low(-19), "no fresh report");
}

#[test]
fn a_low_battery_sweeps_once_in_five_minutes() {
    let (r, mut s) = (regs(), Scanner::new());
    set_battery_state(PRESENT | 12);
    let sweep_ms = SCAN_CHANNELS.len() as i64 * 300;
    let half_hour = 30 * 60_000;
    let n = sweeps_over(&mut s, &r, half_hour);
    let most = half_hour / (LOW_BATTERY_REST_MS as i64 + sweep_ms) + 1;
    assert!(n >= 1 && n as i64 <= most, "{n} sweeps in half an hour, at most {most}");
    set_battery_state(-19);
}

#[test]
fn on_the_charger_the_scan_sweeps_back_to_back() {
    let (r, mut s) = (regs(), Scanner::new());
    set_battery_state(PRESENT | AC_KNOWN | AC_ONLINE | 12);
    let n = sweeps_over(&mut s, &r, 60_000);
    assert!(n >= 10, "{n} sweeps in a minute on the charger");
    set_battery_state(-19);
}

#[test]
fn the_charger_plugged_in_ends_the_rest_after_it() {
    let (r, mut s) = (regs(), Scanner::new());
    set_battery_state(PRESENT | 12);
    assert_eq!(sweeps_over(&mut s, &r, 10_000), 1, "one sweep, then the rest");
    set_battery_state(PRESENT | AC_KNOWN | AC_ONLINE | 12);
    // The rest already begun runs out; the sweeps after it are back to back.
    let n = sweeps_over(&mut s, &r, LOW_BATTERY_REST_MS as i64 + 60_000);
    assert!(n >= 10, "{n} sweeps once the rest ran out");
    set_battery_state(-19);
}
