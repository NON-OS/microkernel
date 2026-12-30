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

//! A caller whose calls to a server that never answers all gave up keeps
//! calling it: each call refused for room takes back the place of one that
//! gave up (reclaim.rs, push.rs). The answer that comes late for a freed
//! place finds no entry and is dropped, and never reaches a later call.

use super::give_up_rule::GiveUp;
use super::model::Server;
use crate::proofs::proofs_2::reply_share::reclaim::reclaim;
use crate::proofs::proofs_2::reply_share::share::{admits, MAX_PER_CALLER, MAX_PER_SERVICE};

const CALLER: u32 = 40;
const OTHER: u32 = 41;

impl Server {
    /// mk_ipc_call as push.rs admits it: a place taken back first when the
    /// queue refuses it. False is EBUSY.
    fn push(&mut self, pid: u32, inbox: &str, token: u64) -> bool {
        let pid_of = pid;
        let calls = &mut self.queues.entry(self.pid).or_default().calls;
        let mine = |c: &std::collections::VecDeque<super::entry::Entry>| {
            c.iter().filter(|e| e.pid == pid_of).count()
        };
        if !admits(calls.len(), mine(calls)) {
            if let Some(at) = reclaim(calls.iter().map(|e| (e.pid, e.given_up)), pid) {
                calls.remove(at);
            }
        }
        if !admits(calls.len(), mine(calls)) {
            self.tidy();
            return false;
        }
        self.call_from(pid, inbox, token);
        true
    }

    fn holds(&mut self, token: u64) -> bool {
        self.queue().is_some_and(|q| q.calls.iter().any(|e| e.token == token))
    }
}

/// A full share of calls the server took and never answered, each given up.
fn a_share_given_up(s: &mut Server) -> Vec<(u64, u64)> {
    (1..=MAX_PER_CALLER as u64)
        .map(|token| {
            assert!(s.push(CALLER, "c", token));
            let id = s.serve(token);
            assert_eq!(s.give_up(token), GiveUp::Marked);
            (token, id)
        })
        .collect()
}

#[test]
fn a_caller_whose_calls_all_gave_up_may_call_again() {
    let mut s = Server::default();
    a_share_given_up(&mut s);
    for token in 100..200 {
        assert!(s.push(CALLER, "c", token), "call {token} refused");
        assert_eq!(s.give_up(token), GiveUp::Marked);
    }
}

#[test]
fn the_oldest_given_up_place_is_the_one_freed() {
    let mut s = Server::default();
    a_share_given_up(&mut s);
    assert!(s.push(CALLER, "c", 100));
    assert!(!s.holds(1) && s.holds(2) && s.holds(100));
}

#[test]
fn a_call_still_waiting_keeps_its_place() {
    let mut s = Server::default();
    for token in 1..=MAX_PER_CALLER as u64 {
        assert!(s.push(CALLER, "c", token));
    }
    assert!(!s.push(CALLER, "c", 100), "EBUSY: every place is owed");
    assert!((1..=MAX_PER_CALLER as u64).all(|t| s.holds(t)));
}

#[test]
fn another_caller_keeps_its_places_given_up_or_not() {
    let mut s = Server::default();
    assert!(s.push(OTHER, "o", 900));
    assert_eq!(s.give_up(900), GiveUp::Marked);
    for token in 1..=MAX_PER_CALLER as u64 {
        assert!(s.push(CALLER, "c", token));
    }
    assert!(!s.push(CALLER, "c", 100), "its own share is waiting");
    assert!(s.holds(900), "a full share takes back only its own places");
}

#[test]
fn a_late_direct_answer_to_a_freed_place_is_dropped() {
    let mut s = Server::default();
    let given = a_share_given_up(&mut s);
    assert!(s.push(CALLER, "c", 100));
    // The server answers the last call it took, whose place is kept, and
    // then the first, whose place went to call 100: neither reaches 100.
    let last = given.last().unwrap().0;
    assert_eq!(s.reply("c"), Some(last), "stamped with its own call");
    assert_eq!(s.reply("c"), Some(2), "an older place that gave up");
    assert!(s.holds(100));
    assert_eq!(s.serve(100), given.last().unwrap().1 + 1);
    assert_eq!(s.reply("c"), Some(100), "call 100 gets its own answer");
}

#[test]
fn a_late_answer_finds_nothing_once_every_place_is_freed() {
    let mut s = Server::default();
    let given = a_share_given_up(&mut s);
    let fresh: Vec<u64> = (100..100 + MAX_PER_CALLER as u64).collect();
    for &t in &fresh {
        assert!(s.push(CALLER, "c", t));
    }
    // Every old place is gone; the new calls are not dequeued yet.
    assert!(given.iter().all(|(t, _)| !s.holds(*t)));
    assert_eq!(s.reply("c"), None, "a direct answer is dropped");
    assert_eq!(s.redirect(), None, "an answer through the endpoint reaches no one");
    for (_, id) in &given {
        assert_eq!(s.begin(*id), None, "MkIpcReplyTo: ENOENT");
    }
    for &t in &fresh {
        s.serve(t);
        assert_eq!(s.reply("c"), Some(t), "each later call gets its own answer");
    }
}

#[test]
fn a_full_service_takes_back_any_place_that_gave_up() {
    let mut s = Server::default();
    let callers = MAX_PER_SERVICE / MAX_PER_CALLER;
    for c in 0..callers as u32 {
        for n in 0..MAX_PER_CALLER as u64 {
            let token = 1000 * (c as u64 + 1) + n;
            assert!(s.push(OTHER + 1 + c, "o", token));
            assert_eq!(s.give_up(token), GiveUp::Marked);
        }
    }
    assert!(s.push(CALLER, "c", 100), "the service is full of calls that gave up");
    assert!(!s.holds(1000) && s.holds(1001) && s.holds(100));
}

const PUSH: &str = include_str!("../../../../src/syscall/microkernel/ipc/pending_reply/push.rs");

#[test]
fn the_kernel_push_takes_a_place_back_as_the_model_does() {
    let at = |what: &str| PUSH.find(what).unwrap_or_else(|| panic!("`{what}` is gone"));
    let lock = at("let mut map = PENDING.lock();");
    let refused = at("if !admits(queue.len(), mine) {");
    let back = at("reclaim(queue.iter().map(|e| (e.pid, e.given_up)), caller_pid)");
    let freed = at("            queue.remove(at);\n");
    let admitted = at("    if admits(queue.len(), mine) {");
    assert!(lock < refused && refused < back && back < freed && freed < admitted);
}
