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

//! The statistic and the line, kept to the NONOS forms
//! (userland/capsule_spawn_proof/src/latency/mod.rs, `spread` and `line`) so
//! the summary reads both systems with one parser and one rule.

/// The median and the 90th percentile of `ns`, sorted in place: the same
/// index rule as NONOS, so both sides pick the same rank of the same count.
pub fn spread(ns: &mut [u64]) -> (u64, u64) {
    ns.sort_unstable();
    match ns.len() {
        0 => (0, 0),
        n => (ns[n / 2], ns[n * 9 / 10]),
    }
}

/// `LINUX latency <what>: p50=<ns> p90=<ns> n=<rounds> clock=<source>`, the
/// NONOS line with the system named first.
pub fn line(what: &str, r: Result<(u64, u64), String>, source: &str) -> String {
    match r {
        Ok((p50, p90)) => {
            format!("LINUX latency {what}: p50={p50} p90={p90} n={} clock={source}", crate::ROUNDS)
        }
        Err(e) => format!("LINUX latency {what}: FAIL {e}"),
    }
}
