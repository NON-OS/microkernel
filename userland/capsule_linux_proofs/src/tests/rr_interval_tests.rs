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

//! sched_rr_get_interval tells a guest the slice the kernel scheduler
//! gives it (call/sched/interval_value.rs), held here to the kernel source:
//! DEFAULT_TIME_SLICE ticks at TICK_HZ.

use crate::calls::rr_interval::{timespec, SLICE_NS};

const SLICE: &str = include_str!("../../../../src/process/scheduler/preemption/state.rs");
const TICK: &str = include_str!("../../../../src/arch/x86_64/interrupt/apic/preemption/install.rs");

fn constant(src: &str, head: &str) -> u64 {
    let at = src.find(head).unwrap_or_else(|| panic!("no {head}"));
    let rest = &src[at + head.len()..];
    rest[..rest.find(';').expect("no end")].trim().parse().expect("a number")
}

#[test]
fn the_interval_is_the_slice_of_the_kernel() {
    let ticks = constant(SLICE, "pub const DEFAULT_TIME_SLICE: u64 =");
    let hz = constant(TICK, "const TICK_HZ: u32 =");
    assert_eq!(SLICE_NS, ticks * 1_000_000_000 / hz);
}

#[test]
fn the_timespec_is_seconds_then_nanoseconds() {
    let b = timespec();
    let secs = u64::from_le_bytes(b[..8].try_into().unwrap());
    let nanos = u64::from_le_bytes(b[8..].try_into().unwrap());
    assert_eq!((secs, nanos), (0, 100_000_000));
    assert!(nanos < 1_000_000_000, "a timespec keeps nanoseconds below a second");
}
