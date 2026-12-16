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

//! Settle reads its inbox before it reads any chain. Its loop is single
//! threaded, so a chain read at start held every caller, refusals included,
//! until the read gave up: an app asking at boot timed out instead of
//! being told EPERM. Checked on the shipping source.

const START: &str = include_str!("../../capsule_nox_settle/src/settle.rs");
const RUNNER: &str = include_str!("../../capsule_nox_settle/src/server/runner.rs");
const TIMER: &str = include_str!("../../capsule_nox_settle/src/drain/timer.rs");

fn body_of<'a>(src: &'a str, head: &str) -> &'a str {
    let at = src.find(head).unwrap_or_else(|| panic!("no {head}"));
    let rest = &src[at..];
    &rest[..rest.find("\n    }\n").unwrap_or(rest.len())]
}

#[test]
fn start_reads_no_chain() {
    let start = body_of(START, "pub fn start()");
    for call in ["check_all", "usable(", "fresh(", "rpc."] {
        assert!(!start.contains(call), "Settle::start calls {call}");
    }
}

#[test]
fn first_drain_waits_after_start() {
    assert!(RUNNER.contains("let mut next_drain = mk_uptime_ms().saturating_add(FIRST_DRAIN_MS);"));
    let line = TIMER
        .lines()
        .find(|l| l.starts_with("pub const FIRST_DRAIN_MS: i64 ="))
        .expect("FIRST_DRAIN_MS");
    let ms: i64 = line
        .rsplit('=')
        .next()
        .expect("a value")
        .trim()
        .trim_end_matches(';')
        .split('*')
        .map(|n| n.trim().parse::<i64>().expect("a number"))
        .product();
    assert!(ms >= 60_000, "the first drain comes {ms} ms after start");
}
