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

//! The Linux side of the CMP-KRN latency comparison: the calls the booted
//! NONOS figures time (userland/capsule_spawn_proof/src/latency), timed the
//! same way on Linux. The clock is that file mounted by path, the rounds and
//! the statistic are the same, so a difference between the two lines is the
//! kernel and not the harness. Not a general Linux benchmark: each case
//! exists because a NONOS case stands beside it.

pub mod boot;
#[path = "../../../userland/capsule_spawn_proof/src/latency/clock.rs"]
mod clock;
pub mod dmesg;
mod futex;
mod gate;
pub mod guest_oslat;
mod pipe;
mod raw;
pub mod stats;
pub mod summary;
pub mod tsc;

use clock::Clock;
pub use raw::{boot_ms, getpid, pin_to, power_off};

/// Rounds timed, after as many again run untimed to warm the caches, as
/// on NONOS (userland/capsule_spawn_proof/src/latency/mod.rs).
pub const ROUNDS: usize = 2000;

/// The message that ends a server thread; a round message is its index,
/// which never reaches it.
const STOP: u64 = u64::MAX;

type Case = fn(&Clock) -> Result<(u64, u64), String>;

/// Each case, its name on the line, and the NONOS case it stands beside.
/// The two pinned futex cases split what a wake across CPUs costs from
/// what the sleep and the switch cost.
const CASES: [(&str, Case); 5] = [
    ("syscall gate (getpid)", gate::getpid),
    ("futex call and reply", |c| futex::exchange(c, None)),
    ("futex call and reply, one CPU", |c| pinned(c, (0, 0))),
    ("futex call and reply, two CPUs", |c| pinned(c, (0, 1))),
    ("pipe call and reply", pipe::call_reply),
];

/// A pinned exchange on a thread of its own, so the pin never outlives
/// the case and the cases after it run where the scheduler puts them.
fn pinned(clock: &Clock, cpus: (usize, usize)) -> Result<(u64, u64), String> {
    std::thread::scope(|s| s.spawn(|| futex::exchange(clock, Some(cpus))).join())
        .unwrap_or_else(|_| Err("the client thread panicked".into()))
}

/// One case: its name, its p50 and p90 in ns or why it failed, and the
/// clock it was read on.
pub type Measured = (&'static str, Result<(u64, u64), String>, &'static str);

/// Each case on one calibrated clock.
pub fn measure() -> Vec<Measured> {
    let clock = Clock::calibrate();
    CASES.iter().map(|(what, case)| (*what, case(&clock), clock.source())).collect()
}

/// The counter rate, then every case, a line each.
pub fn run() {
    println!("{}", tsc::line(tsc::hz_over(std::time::Duration::from_millis(200))));
    for (what, r, source) in measure() {
        println!("{}", stats::line(what, r, source));
    }
}
