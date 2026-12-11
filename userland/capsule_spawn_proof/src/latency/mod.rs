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

//! The booted figures beside docs/kernel/ipc-latency.md host ones: an
//! endpoint call and its reply between two threads of this process, and the
//! cheapest call through the whole syscall gate, each round timed alone on
//! the booted kernel, trap and switch included. One line each on serial,
//! `NONOS latency <what>: p50=<ns> p90=<ns> n=<rounds> clock=<source>`,
//! then `NONOS LATENCY DONE` (userland/capsule_spawn_proof/latency.sh).

mod clock;
mod gate;
mod ipc;

/// Rounds timed, after as many again run untimed to warm the caches.
pub(super) const ROUNDS: usize = 2000;

/// The median and the 90th percentile of `ns`, sorted in place.
pub(super) fn spread(ns: &mut [u64]) -> (u64, u64) {
    ns.sort_unstable();
    match ns.len() {
        0 => (0, 0),
        n => (ns[n / 2], ns[n * 9 / 10]),
    }
}

fn line(what: &str, r: Result<(u64, u64), String>, source: &str) {
    match r {
        Ok((p50, p90)) => {
            println!("NONOS latency {what}: p50={p50} p90={p90} n={ROUNDS} clock={source}")
        }
        Err(e) => println!("NONOS latency {what}: FAIL {e}"),
    }
}

pub fn run() {
    let clock = clock::Clock::calibrate();
    line("ipc call and reply", ipc::call_reply(&clock), clock.source());
    line("syscall gate (MkGetPid)", gate::getpid(&clock), clock.source());
    println!("NONOS LATENCY DONE");
}
