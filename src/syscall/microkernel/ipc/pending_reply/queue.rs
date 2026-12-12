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

//! The calls one server owes a reply, and `served`: the token of the
//! request the receive of that exact pid took last, 0 for a request of a kernel
//! sender or none. It lives beside the queue in PENDING, so it is read
//! and written in the same hold as the entries it pairs, and a thread
//! with another pid can never reach it. Pure, so the host runs it.

use alloc::collections::{BTreeMap, VecDeque};

use super::entry::Entry;

/// The pending calls of one server, oldest first, and the token it took last.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Queue {
    pub(crate) calls: VecDeque<Entry>,
    pub(crate) served: u64,
}

/// Every server owed a reply, keyed by its exact pid. A server is here
/// only while some call waits on it: a dequeue writes `served` of a queue
/// already here and never adds one, so the map holds no more servers than
/// calls are queued.
pub(crate) type Queues = BTreeMap<u32, Queue>;

/// Drop the queue of `server` once its last call is gone, `served` with it:
/// no call is left for that token to answer.
pub(crate) fn drop_if_empty(queues: &mut Queues, server: u32) {
    if queues.get(&server).is_some_and(|q| q.calls.is_empty()) {
        queues.remove(&server);
    }
}
