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

//! A call that gave up after its wait (a five second app call, say) and is
//! answered late, followed at once by the next call of the same caller to
//! the same server and to another: neither later call ever gets the first
//! answer. Every answer carries the token of the call it answers, and the
//! caller takes only the token it waits on (recv_reply.rs); the late one
//! is spent unsent (call/given_up.rs), or reaches the inbox with the old
//! token and is dropped there.

use super::give_up_rule::GiveUp;
use super::model::{Server, SERVER};

const OTHER: u32 = SERVER + 1;
const FIRST: u64 = 11;
const AGAIN: u64 = 12;
const ELSEWHERE: u64 = 13;

/// What the caller waiting on `want` takes of an answer stamped `stamped`,
/// as recv_reply_correlated does: only its own token.
fn taken(stamped: Option<u64>, want: u64) -> bool {
    stamped == Some(want)
}

/// The caller `a` calls the server, the server takes it, the wait runs out,
/// and the next two calls go out at once, before any answer.
fn after_a_give_up() -> (Server, u64) {
    let mut s = Server::default();
    s.call("a", FIRST);
    let id = s.serve(FIRST);
    assert_eq!(s.give_up(FIRST), GiveUp::Marked);
    s.call("a", AGAIN);
    s.pid = OTHER;
    s.call("a", ELSEWHERE);
    s.pid = SERVER;
    (s, id)
}

/// The two later calls, each answered in turn: each takes its own answer.
fn later_calls_answered(s: &mut Server) {
    assert_eq!(s.serve(AGAIN), 2, "the next call to the same server");
    let again = s.reply("a");
    assert!(taken(again, AGAIN) && !taken(again, FIRST));
    s.pid = OTHER;
    s.serve(ELSEWHERE);
    let elsewhere = s.reply("a");
    assert!(taken(elsewhere, ELSEWHERE) && !taken(elsewhere, FIRST));
    s.pid = SERVER;
}

#[test]
fn a_late_answer_by_request_id_is_spent_unsent() {
    let (mut s, id) = after_a_give_up();
    assert_eq!(s.reply_to(id), None, "ETIMEDOUT: the call gave up");
    let stray = s.reply("a");
    assert!(!taken(stray, AGAIN), "a second reply to it takes no later call: {stray:?}");
    later_calls_answered(&mut s);
}

#[test]
fn a_late_direct_answer_keeps_the_first_token_and_is_dropped() {
    let (mut s, _) = after_a_give_up();
    let late = s.reply("a");
    assert_eq!(late, Some(FIRST), "stamped with the call it answers");
    assert!(!taken(late, AGAIN) && !taken(late, ELSEWHERE));
    later_calls_answered(&mut s);
}

#[test]
fn a_late_answer_through_the_reply_endpoint_keeps_the_first_token() {
    let (mut s, _) = after_a_give_up();
    let late = s.redirect().map(|(_, token)| token);
    assert_eq!(late, Some(FIRST));
    assert!(!taken(late, AGAIN) && !taken(late, ELSEWHERE));
    later_calls_answered(&mut s);
}
