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

//! A CPU is said stalled only past the bound, never before its first tick,
//! and the tick of every CPU stamps it and looks at the others.

use super::stall_rule::{line, stalled, LINE_MAX, STALL_NS};

const STALL: &str = include_str!("../../../../src/interrupts/timer/stall.rs");
const TICK: &str = include_str!("../../../../src/interrupts/timer/tick.rs");

#[test]
fn a_cpu_is_stalled_only_from_the_bound_on() {
    assert_eq!(STALL_NS, 2_000_000_000);
    let last = 5_000_000_000;
    assert!(!stalled(last + STALL_NS - 1, last));
    assert!(stalled(last + STALL_NS, last));
    assert!(!stalled(last - 1, last), "a stamp after the reading is no stall");
    assert!(!stalled(u64::MAX, 0), "a CPU that never ticked is not judged");
}

#[test]
fn the_line_names_the_cpu_the_time_and_what_it_runs() {
    let mut out = [0u8; LINE_MAX];
    let n = line(&mut out, 3, 2_345_678_901, false, 78);
    assert_eq!(&out[..n], b"[STALL] cpu=3 took no tick for 2345 ms, busy, running pid 78");
    let n = line(&mut out, 255, u64::MAX, true, u32::MAX);
    let said = core::str::from_utf8(&out[..n]).unwrap();
    assert!(said.ends_with(" ms, idle, running pid 4294967295"), "{said}");
}

#[test]
fn every_tick_stamps_and_looks_once_per_stall() {
    assert!(TICK.contains("super::stall::on_tick(crate::time::now_ns());"));
    let stamp = STALL.find("LAST_NS[me].store(now_ns, Ordering::Release);").unwrap();
    let rearm = STALL.find("SAID[me].store(false, Ordering::Release);").unwrap();
    let once = STALL.find("SAID[cpu].swap(true, Ordering::AcqRel)").unwrap();
    assert!(stamp < rearm && rearm < once);
    assert!(STALL.contains("if cpu == me || !crate::smp::cpu_is_online(cpu) {"));
    let write = STALL.find("if !crate::sys::serial::core::try_write_line(&out[..n]) {").unwrap();
    let retry = STALL.find("SAID[cpu].store(false, Ordering::Release);").unwrap();
    assert!(write < retry, "a line the lock refused is tried at the next tick");
    assert!(!STALL.contains("Vec") && !STALL.contains("serial::print"), "no heap, no wait");
}
