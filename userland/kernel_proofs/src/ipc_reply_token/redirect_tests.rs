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

use super::model::Server;
use super::served::dequeued;

/// A redirect reply answers the request the server dequeued last, whoever
/// called first, and only once.
#[test]
fn a_redirect_answers_the_last_dequeued_call_once() {
    let mut s = Server::default();
    s.call("c", 1);
    s.call("d", 2);
    s.serve(2);
    assert_eq!(s.redirect(), Some(("d".to_string(), 2)), "not the front, c's");
    assert_eq!(s.redirect(), None, "a second reply to call 2");
    s.serve(1);
    assert_eq!(s.redirect(), Some(("c".to_string(), 1)));
}

/// A request a kernel sender made carries token 0 and is owed no call: the
/// server's reply to it reaches no capsule, and leaves every call owed.
#[test]
fn a_redirect_to_a_kernel_request_reaches_no_one() {
    let mut s = Server::default();
    s.call("c", 1);
    s.serve(0);
    assert_eq!(s.redirect(), None);
    s.serve(1);
    assert_eq!(s.redirect(), Some(("c".to_string(), 1)));
}

/// A dequeue marks only the call it took: an undequeued call stays out of
/// reach of a direct reply and a redirect alike.
#[test]
fn a_dequeue_marks_its_own_call_only() {
    let mut s = Server::default();
    s.call("c", 1);
    s.call("c", 2);
    s.serve(2);
    assert_eq!(s.reply("c"), Some(2));
    assert_eq!(s.reply("c"), None, "call 1 is still in the inbox");
    assert_eq!(s.redirect(), None);
    s.serve(1);
    assert_eq!(s.reply("c"), Some(1));
}

/// A thread whose pid is that of the server plus 1 024 receives between
/// the dequeue of the server and its reply, the message of a kernel sender:
/// the redirect of the server still answers the call it took.
#[test]
fn an_alias_pid_receiving_leaves_the_reply_paired() {
    let mut s = Server::default();
    s.call("c", 1);
    s.serve(1);
    let alias = s.pid + 1024;
    s.queues.entry(alias).or_default();
    assert_eq!(dequeued(&mut s.queues, alias, 0), 0);
    assert_eq!(s.served(), 1, "the alias wrote the served token of the server");
    assert_eq!(s.redirect(), Some(("c".to_string(), 1)));
}

/// A request of a kernel sender dequeued after a call sets `served` to 0, so
/// the reply after it answers no earlier call.
#[test]
fn a_kernel_sender_dequeue_sets_served_to_zero() {
    let mut s = Server::default();
    s.call("c", 1);
    s.serve(1);
    s.serve(0);
    assert_eq!(s.served(), 0);
    assert_eq!(s.redirect(), None);
}

/// `pop` sets `served` to 0, even when it answers nothing.
#[test]
fn a_redirect_sets_served_to_zero() {
    let mut s = Server::default();
    s.call("c", 1);
    s.call("d", 2);
    s.serve(2);
    assert_eq!(s.redirect(), Some(("d".to_string(), 2)));
    assert_eq!(s.served(), 0);
    s.serve(3);
    assert_eq!(s.redirect(), None, "a token no call carries");
    assert_eq!(s.served(), 0);
}
