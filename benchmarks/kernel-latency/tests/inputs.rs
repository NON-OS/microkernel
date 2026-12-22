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
//! The summary and boot readers on logs they were never meant for: lines
//! built at random from the pieces real logs hold, cut and joined, seeded
//! so a failure repeats. Each gives a table or no row, never a panic, so a
//! cut serial log or a stray line cannot end a run without its summary.

use kernel_latency_linux::{boot, summary};

const PIECES: [&str; 22] = [
    "LINUX",
    "NONOS",
    " latency ",
    "futex call and reply",
    ": ",
    "p50=",
    "p90=",
    "n=",
    "clock=",
    "tsc",
    "FAIL ",
    "18446744073709551615",
    "99999999999999999999",
    "12",
    " ",
    "=",
    "[BENCH] ",
    "\n",
    "kernel_entry",
    "init_enter_userspace",
    "LINUX boot first_user_ms=",
    "0",
];

/// xorshift64: enough to spread the cases, with no crate to fetch.
fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn any_log_gives_tables_and_never_panics() {
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    for _ in 0..3000 {
        let mut log = String::new();
        for _ in 0..next(&mut state) % 40 {
            log.push_str(PIECES[(next(&mut state) % PIECES.len() as u64) as usize]);
        }
        let logs =
            vec![("NONOS, KVM guest".to_string(), log.clone()), ("Linux".to_string(), log.clone())];
        for line in log.lines() {
            let _ = summary::parse(line);
        }
        assert!(summary::table(&logs).starts_with('|'));
        let _ = boot::first_user_ms(&log);
        let _ = boot::table(&logs);
    }
}
