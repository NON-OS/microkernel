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
//! What a slow pass of the server says (capsule_driver_xhci
//! server/slow_line.rs), and that every request gets an answer: the
//! multiplexer, fed hostile requests behind more than its first controller,
//! sends exactly one reply for each (`call` counts them), and the loop
//! answers E_IO for a request whose handlers sent none.

use super::bench::Bench;
use super::hc_device::lock;
use crate::protocol::{OP_BULK_IN, OP_CONFIGURE_BULK};
use crate::server::late_line::{late, CALLER_WAIT_MS};
use crate::server::reply::replies;
use crate::server::slow_line::{pass, slow, too_late, unanswered, Said, SLOW_MS};

const RUNNER: &str = include_str!("../../../capsule_driver_xhci/src/server/runner.rs");
const REPLY: &str = include_str!("../../../capsule_driver_xhci/src/server/reply.rs");
const HIGH_SPEED: u32 = 3;

#[test]
fn an_answer_between_the_slow_mark_and_the_late_line_is_said() {
    assert!(slow(OP_BULK_IN, SLOW_MS - 1, 0).is_none(), "under the mark");
    let line = slow(OP_BULK_IN, 7_000, 6_500).expect("said");
    assert!(line.contains("7000 ms") && line.contains("6500 ms of it in the inbox"), "{line}");
    assert!(slow(OP_BULK_IN, CALLER_WAIT_MS, 0).is_some(), "at the late line");
    for took in [SLOW_MS, 5_000, CALLER_WAIT_MS, CALLER_WAIT_MS + 1] {
        let said =
            slow(OP_BULK_IN, took, 0).is_some() as u8 + late(OP_BULK_IN, took).is_some() as u8;
        assert_eq!(said, 1, "{took} ms said by exactly one line");
    }
}

#[test]
fn a_pass_is_said_from_the_mark() {
    assert!(pass("the sweep", SLOW_MS - 1).is_none());
    assert!(pass("the sweep", SLOW_MS).expect("said").contains("the sweep took 2000 ms"));
}

#[test]
fn each_refused_errno_is_said_the_first_time() {
    let mut said = Said::new();
    assert!(said.refused(OP_BULK_IN, -11).expect("first").contains("errno -11"));
    assert!(said.refused(OP_BULK_IN, -11).is_none(), "the same errno");
    assert!(said.refused(OP_BULK_IN, -105).is_some(), "another errno");
}

#[test]
fn the_loop_says_and_answers_what_it_did_not_serve() {
    assert!(too_late(OP_BULK_IN, 12_400).contains("E_AGAIN untouched, 12400 ms"));
    assert!(unanswered(OP_BULK_IN).contains("answered E_IO"));
    let at = RUNNER.find("mux.dispatch(&req, body, &mut tx);").expect("dispatch");
    let after = &RUNNER[at..];
    let fallback = after.find("if crate::server::reply::replies() == 0 {").expect("fallback");
    assert!(after[fallback..].trim_start().contains("reply_with_status(&mut tx, &req, E_IO);"));
    let late_branch = RUNNER.find("if too_late(").expect("too_late branch");
    let cont = late_branch + RUNNER[late_branch..].find("continue;").expect("continue");
    assert!(
        RUNNER[late_branch..cont].contains("slow_line::too_late("),
        "the E_AGAIN answer is said"
    );
    assert!(REPLY.contains("let rc = if pid != 0"), "the result of the reply is kept");
    assert!(!REPLY.contains("let _ = ipc_reply") && !REPLY.contains("let _ = ipc_send"));
}

#[test]
fn a_reply_is_counted_and_the_count_starts_with_the_request() {
    let mut b = Bench::new(HIGH_SPEED);
    let _ = b.call(crate::protocol::OP_HEALTHCHECK, &[]);
    assert_eq!(replies(), 1);
    crate::server::reply::set_sender(0);
    assert_eq!(replies(), 0, "a request taken starts at none");
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

fn hostile(b: &mut Bench, rounds: u32, seed: u64) {
    let slot = b.root_device();
    let mut rng = Rng(seed);
    for _ in 0..rounds {
        let op = match rng.next() % 4 {
            0 => rng.next() as u16,
            _ => (1 + rng.next() % 0x22) as u16,
        };
        if op == OP_CONFIGURE_BULK {
            continue;
        }
        let len = (rng.next() % 12) as usize;
        let mut body: Vec<u8> = (0..len).map(|_| rng.next() as u8).collect();
        if !body.is_empty() && rng.next().is_multiple_of(2) {
            body[0] = slot;
        }
        let _ = b.call(op, &body);
    }
}

#[test]
fn behind_two_controllers_each_request_gets_one_reply() {
    let mut b = Bench::new(HIGH_SPEED);
    lock(&b.hc).answer = |s| vec![0x5A; (s.length as usize).min(40)];
    let _second = b.second_controller();
    hostile(&mut b, 400, 0x2545_F491_4F6C_DD1D);
}

#[test]
fn with_a_second_controller_found_and_not_up_each_request_gets_one_reply() {
    let mut b = Bench::new(HIGH_SPEED);
    lock(&b.hc).answer = |s| vec![0x5A; (s.length as usize).min(40)];
    b.found_two();
    hostile(&mut b, 400, 0x9E37_79B9_7F4A_7C15);
}
