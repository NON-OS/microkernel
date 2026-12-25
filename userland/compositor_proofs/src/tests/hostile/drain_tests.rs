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

//! The serve loop as written: a passed commit is answered and not counted
//! in the frame's batch, every pass still ends, the rule's order holds
//! (counted, then frame, then counts started again), and the handler takes
//! commits through the pure rule the proofs run.

use crate::runner::pass_rule::passes;

const DRAIN: &str = include_str!("../../../../compositor/src/server/runner/drain.rs");
const ENTRY: &str = include_str!("../../../../compositor/src/server/runner/entry.rs");
const HANDLER: &str = include_str!("../../../../compositor/src/server/handlers/damage_commit.rs");
const INBOX: &str = include_str!("../../../../../src/ipc/nonos_inbox/registry.rs");

#[test]
fn only_a_commit_from_a_program_cut_short_is_passed() {
    assert!(passes(true, true));
    assert!(!passes(true, false), "a commit in its share is counted");
    assert!(!passes(false, true), "a flooder's other requests are counted");
    assert!(!passes(false, false));
}

#[test]
fn a_pass_ends_after_its_batch_or_after_as_many_passed_as_the_inbox_holds() {
    assert!(DRAIN.contains("while served < MAX_BATCH && passed < MAX_PASSED {"));
    assert!(DRAIN.contains("const MAX_PASSED: usize = 1024;"));
    assert!(INBOX.contains("pub const DEFAULT_INBOX_CAPACITY: usize = 1024;"));
    let asked = DRAIN.find("ctx.flood.dropping(sender_pid)").expect("asked before");
    let served = DRAIN.find("dispatch(ctx, sender_pid, req, body, tx)").expect("served");
    assert!(asked < served, "whether it passes is asked before it is served");
    let pass =
        DRAIN.find("if passing {\n            passed += 1;\n            continue;\n        }");
    let count = DRAIN.find("        served += 1;\n        // The requests");
    assert!(pass.is_some_and(|p| served < p && count.is_some_and(|c| p < c)));
    // A message that does not parse is counted too: a stream of them ends
    // the pass, where uncounted it would hold the frame for as long as it
    // came.
    assert!(DRAIN.contains(
        "let _ = respond::status(sender_pid, &req, code, tx);\n                served += 1;\n                continue;"
    ));
}

#[test]
fn every_pass_looks_at_the_windows_before_its_frame_and_starts_the_counts_after_it() {
    let look = ENTRY.find("look(&mut ctx, now);").expect("look");
    let tick = ENTRY.find("let ticked = frame_pacer::tick(&mut ctx);").expect("tick");
    let done = ENTRY.find("ctx.flood.frame_done();").expect("counts");
    assert!(look < tick && tick < done);
    assert_eq!(ENTRY.matches("frame_done()").count(), 1);
}

#[test]
fn the_handler_takes_every_commit_through_the_rule_and_answers_it() {
    assert!(HANDLER.contains("let _ = commit(f, sender_pid, r, nonos_libc::mk_uptime_ms());"));
    assert!(!HANDLER.contains("accumulate"), "no damage but the rule's");
    assert!(HANDLER.contains("respond::status(sender_pid, req, E_INVAL, tx)"), "bad box refused");
}
