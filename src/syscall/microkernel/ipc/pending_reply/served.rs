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

//! What a dequeue, a redirect reply and a direct reply do to `served`
//! (queue.rs), each on the queue of the exact server pid alone. Pure, so
//! the host runs them (kernel_proofs::ipc_reply_token).

use alloc::string::String;

use super::entry::Entry;
use super::queue::{drop_if_empty, Queues};
use super::reply_rule::pick;
use super::served_rule::{eligible, mark, redirect_at};

/// `server` took the request carrying `token` (0 for a kernel sender): it
/// becomes `served` and its call is marked dequeued. The request id of
/// the call, 0 for none. No queue is added: with none, no call is owed.
pub(crate) fn dequeued(queues: &mut Queues, server: u32, token: u64) -> u64 {
    let Some(queue) = queues.get_mut(&server) else { return 0 };
    queue.served = token;
    if token == 0 {
        return 0;
    }
    mark(queue.calls.iter_mut(), token).unwrap_or(0)
}

/// The redirect reply of `server`: the call of its `served` token, taken
/// out, as (pid, inbox, token). `served` goes to 0 either way, so a second
/// reply to the same request finds nothing.
pub(crate) fn redirect(queues: &mut Queues, server: u32) -> Option<(u32, String, u64)> {
    let queue = queues.get_mut(&server)?;
    let want = core::mem::take(&mut queue.served);
    let at = redirect_at(queue.calls.iter(), want)?;
    let entry = queue.calls.remove(at).map(|e| (e.pid, e.inbox, e.token));
    drop_if_empty(queues, server);
    entry
}

/// The direct reply of `server` to `inbox` (reply_rule.rs): the token of
/// the call it answers, taken out.
pub(crate) fn direct(queues: &mut Queues, server: u32, inbox: &str) -> Option<u64> {
    let queue = queues.get_mut(&server)?;
    let entries = queue.calls.iter().map(|e| (e.inbox.as_str(), e.token, eligible(e)));
    let at = pick(entries, inbox, queue.served)?;
    let token = queue.calls.remove(at)?.token;
    drop_if_empty(queues, server);
    Some(token)
}

/// When the call `server` took last was queued, while it is a call of
/// `caller` still queued: its `served` token names it. The calls of a dead
/// caller leave every queue (death.rs) and a token is never given twice, so
/// a pid handed out again to another process never matches.
pub(crate) fn served_call(queues: &Queues, server: u32, caller: u32) -> Option<u64> {
    let q = queues.get(&server).filter(|q| q.served != 0)?;
    let e = q.calls.iter().find(|e| e.token == q.served)?;
    (e.pid == caller && owed(e)).then_some(e.queued_ms)
}

// With `nonos-staged-load` the call must also be owed its reply, dequeued,
// not being answered and not given up (ADR 0004, installer page, rule 4).
#[cfg(feature = "nonos-staged-load")]
fn owed(e: &Entry) -> bool {
    eligible(e) && !e.given_up
}

// Without it, any queued call the server took binds, as on main.
#[cfg(not(feature = "nonos-staged-load"))]
fn owed(_: &Entry) -> bool {
    true
}
