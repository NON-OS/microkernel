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

//! The served token of a server under a thread whose pid aliases it modulo
//! 1 024: a direct reply still answers the call the server took, and the
//! broker binding of attest (served.rs `served_call`) holds for the caller it
//! serves and no other, a pid handed out again included.

use super::model::Server;
use super::served::{dequeued, served_call};

/// The pid of a thread that aliases the server of the model modulo 1 024.
fn alias(s: &Server) -> u32 {
    s.pid + 1024
}

/// Two calls from one inbox; the server takes the later one, then the
/// alias receives. The direct reply answers the later call, not the older.
#[test]
fn a_direct_reply_stays_paired_under_an_alias_receive() {
    let mut s = Server::default();
    s.call("c", 1);
    s.call("c", 2);
    s.serve(1);
    s.serve(2);
    let a = alias(&s);
    s.queues.entry(a).or_default();
    dequeued(&mut s.queues, a, 0);
    assert_eq!(s.reply("c"), Some(2), "the call the server took last");
    assert_eq!(s.reply("c"), Some(1));
}

/// The calls and dequeues of the alias stay in its own queue.
#[test]
fn an_alias_dequeue_marks_and_records_only_its_own_queue() {
    let mut s = Server::default();
    s.call("c", 1);
    let a = alias(&s);
    s.queues.entry(a).or_default();
    assert_eq!(dequeued(&mut s.queues, a, 1), 0, "token 1 is not owed by the alias");
    assert_eq!(s.served(), 0);
    assert_eq!(s.redirect(), None, "call 1 was never dequeued by the server");
}

/// The broker binds the caller of the request it took last, and only while
/// that call is owed: a pid that aliases the caller, a caller with no call
/// served, and a pid whose call left with its death all fail.
#[test]
fn the_broker_binds_only_the_caller_it_serves() {
    let mut s = Server::default();
    s.call_from(40, "r40", 5);
    s.call_from(41, "r41", 6);
    assert!(served_call(&s.queues, s.pid, 40).is_none(), "nothing dequeued yet");
    s.serve(5);
    assert!(served_call(&s.queues, s.pid, 40).is_some());
    assert!(served_call(&s.queues, s.pid, 41).is_none(), "queued, not served");
    assert!(served_call(&s.queues, alias(&s), 40).is_none(), "another pid serves nothing");
    let a = alias(&s);
    s.queues.entry(a).or_default();
    dequeued(&mut s.queues, a, 0);
    assert!(served_call(&s.queues, s.pid, 40).is_some(), "an alias receive keeps the binding");
    if let Some(q) = s.queue() {
        q.calls.retain(|e| e.pid != 40);
    }
    assert!(served_call(&s.queues, s.pid, 40).is_none(), "pid 40 handed out again has no call");
    s.serve(0);
    assert!(
        served_call(&s.queues, s.pid, 41).is_none(),
        "a request of a kernel sender binds no one"
    );
}

/// A dequeue by a pid that owes no call adds no queue, so the map holds no
/// more servers than calls are queued, the bound share.rs sets.
#[test]
fn a_dequeue_with_no_queue_adds_none() {
    let mut s = Server::default();
    s.call("c", 1);
    let (a, before) = (alias(&s), s.queues.len());
    assert_eq!(dequeued(&mut s.queues, a, 7), 0);
    assert_eq!(dequeued(&mut s.queues, a, 0), 0);
    assert_eq!(s.queues.len(), before, "a dequeue never adds a queue");
}
