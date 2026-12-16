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

//! How long nsh.front lets a connection stay silent (NKA-2026-010): a peer
//! that connects and says nothing held the only session for the whole 30 s
//! handshake bound, and again on its next connection. Every second of every
//! start, heard or not, against the rule of the kernel and the session loop
//! that asks it.

use crate::hello::{silent_too_long, HELLO_MS};

const SESSION: &str = include_str!("../../../capsule_nsh_front/src/session.rs");

#[test]
fn a_silent_connection_is_closed_at_hello_ms_and_a_speaking_one_never() {
    for since in [0, 1, 7_000, u64::MAX - HELLO_MS] {
        for after in 0..=2 * HELLO_MS / 250 {
            let now = since.saturating_add(after * 250);
            let late = now - since >= HELLO_MS;
            assert_eq!(silent_too_long(false, since, now), late, "{since} +{}", after * 250);
            assert!(!silent_too_long(true, since, now));
        }
    }
    const { assert!(HELLO_MS * 6 <= 30_000, "well inside the handshake bound") };
}

#[test]
fn a_clock_that_steps_back_closes_nothing() {
    assert!(!silent_too_long(false, 10_000, 9_000));
}

#[test]
fn the_session_asks_every_round_and_counts_the_first_bytes_heard() {
    let run = &SESSION[SESSION.find("fn run(").expect("run")..];
    let ask =
        run.find("if crate::hello::silent_too_long(heard, since, clock::now()) {").expect("asked");
    let recv = run.find("match net.recv(child, seq) {").expect("the read");
    assert!(ask < recv, "asked before each read");
    let data = &run[run.find("Recv::Data(d) => {").expect("data")..];
    assert!(data.starts_with("Recv::Data(d) => {\n                heard = true;"));
}
