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

//! The fronts read as text: net.anon numbers the grant ops as this crate
//! does, both fronts gate every request and stream open, and neither logs
//! or keeps the argv or says more of a decision than its code.

extern crate std;

use alloc::vec::Vec;

/// net.anon serves the ops the personality sends: its protocol names them by
/// number, and these are the numbers this crate gives the personality.
#[test]
fn net_anon_names_the_grant_ops_by_the_same_numbers() {
    use crate::wire::{ANON_OP_GRANT_BOX, ANON_OP_GRANT_POLICY};
    let ops = include_str!("../../../capsule_net_anon/src/protocol/ops.rs");
    assert!(ops.contains(&std::format!("pub const OP_GRANT_POLICY: u16 = {ANON_OP_GRANT_POLICY};")));
    assert!(ops.contains(&std::format!("pub const OP_GRANT_BOX: u16 = {ANON_OP_GRANT_BOX};")));
}

const ANON_GATE: &str = include_str!("../../../capsule_net_anon/src/server/grant.rs");

const ANON_RUNNER: &str = include_str!("../../../capsule_net_anon/src/server/runner.rs");

const SOCKS_GATE: &str = include_str!("../../../capsule_socks5/src/server/grant.rs");

const SOCKS_RUN: &str = include_str!("../../../capsule_socks5/src/server/run.rs");

const SOCKS_FEED: &str = include_str!("../../../capsule_socks5/src/server/feed.rs");

fn at(src: &str, needle: &str) -> usize {
    src.find(needle).unwrap_or_else(|| panic!("{needle} is gone"))
}

/// Both fronts ask the grant before anything else is served, and open a
/// stream only where the grant reaches.
#[test]
fn both_fronts_gate_every_request_and_every_stream_open() {
    assert!(
        at(ANON_RUNNER, "if gate(&mut grants, sender, frame, &mut tx) {")
            < at(ANON_RUNNER, "if answer(&mut front")
    );
    assert!(ANON_GATE.contains(
        "const GRANTED_OPS: [u16; 4] = [OP_OPEN_STREAM, OP_SEND, OP_RECV, OP_CLOSE_STREAM];"
    ));
    assert!(ANON_GATE.contains("grants.may_reach(sender, host, port, &facts)"));
    assert!(
        at(SOCKS_RUN, "super::grant::gate(sender, &rx[..n as usize])")
            < at(SOCKS_RUN, "match ask(&rx[..n as usize])")
    );
    let guard = at(SOCKS_FEED, "super::grant::may_open(super::who::pid_of(pid), &dest)");
    assert!(
        guard < at(SOCKS_FEED, "server.manager.open(pid)")
            && guard < at(SOCKS_FEED, "open_tunnel(id, &dest)")
    );
}

/// The argv a box grant is read from is never logged or kept by a front.
#[test]
fn no_front_logs_or_keeps_the_argv() {
    for gate in [ANON_GATE, SOCKS_GATE] {
        for said in ["mk_debug", "println", "say(", "trace", "argv"] {
            assert!(
                !gate
                    .lines()
                    .filter(|l| !l.trim_start().starts_with("//"))
                    .any(|l| l.contains(said)),
                "{said}"
            );
        }
    }
    let by_box = include_str!("../by_box.rs");
    assert!(by_box.contains("Ok(Grant::Boxed { dests })"), "only the destinations are kept");
}

const ANON_LINE: &str = include_str!("../../../capsule_net_anon/src/server/grant_line.rs");

const SOCKS_LINE: &str = include_str!("../../../capsule_socks5/src/server/grant_line.rs");

/// Each front says a grant decision on the serial log by its code alone:
/// the one function of the line takes a u8 and nothing the decision read.
#[test]
fn each_front_says_a_decision_by_its_code_alone() {
    for (line, gate) in [(ANON_LINE, ANON_GATE), (SOCKS_LINE, SOCKS_GATE)] {
        let code: Vec<&str> = line
            .lines()
            .filter(|l| !l.trim_start().starts_with("//") && !l.trim().is_empty())
            .collect();
        assert_eq!(code.iter().filter(|l| l.contains("fn ")).count(), 1, "one function");
        assert!(code.iter().any(|l| l.contains("pub fn said(code: u8) {")));
        for word in ["argv", "host", "dest", "policy", "measure", "program"] {
            assert!(!code.iter().any(|l| l.contains(word)), "{word}");
        }
        assert_eq!(gate.matches("super::grant_line::said(").count(), 1, "one decision line");
    }
    assert!(SOCKS_LINE.contains("super::trace::step(b\"grant\", u64::from(code));"));
    assert!(ANON_LINE.contains("crate::trace::say_num(b\"grant\", u64::from(code));"));
}
