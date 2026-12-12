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

//! The pending replies of a server as the kernel keeps them: one map of queues
//! keyed by exact pid (pending_reply/queue.rs), entries marked, paired and
//! taken by pending_reply/served.rs as mark.rs, take_reply.rs and pop.rs
//! call it; MkIpcReplyTo and a caller giving up in model_answer.rs.

use super::entry::Entry;
use super::queue::{drop_if_empty, Queue, Queues};
use super::served::{dequeued, direct, redirect};

/// The pid the server of the model runs as.
pub(super) const SERVER: u32 = 7;

pub(super) struct Server {
    /// The queue of every server, as PENDING holds them.
    pub(super) queues: Queues,
    /// The pid of this server.
    pub(super) pid: u32,
    /// The last request id given out (request_ids.rs).
    last_id: u64,
}

impl Default for Server {
    fn default() -> Self {
        Server { queues: Queues::new(), pid: SERVER, last_id: 0 }
    }
}

impl Server {
    /// A caller's mk_ipc_call: its entry, pushed.
    pub(super) fn call(&mut self, inbox: &str, token: u64) {
        self.call_from(0, inbox, token);
    }

    /// The mk_ipc_call of the caller `pid`, as push.rs queues it.
    pub(super) fn call_from(&mut self, pid: u32, inbox: &str, token: u64) {
        self.last_id += 1;
        let entry = Entry::new(pid, inbox.to_string(), token, self.last_id);
        self.queues.entry(self.pid).or_default().calls.push_back(entry);
    }

    /// The server's receive took the request carrying `token`
    /// (pending_reply/mark.rs): the id MkIpcRecvReq tells it, 0 for none.
    pub(super) fn serve(&mut self, token: u64) -> u64 {
        dequeued(&mut self.queues, self.pid, token)
    }

    /// The server's mk_ipc_reply to `inbox`: the token the reply is stamped
    /// with, or None when it is dropped.
    pub(super) fn reply(&mut self, inbox: &str) -> Option<u64> {
        direct(&mut self.queues, self.pid, inbox)
    }

    /// The server's reply through its own reply endpoint (pop.rs): the
    /// caller's inbox and token, or None when it reaches no one. Either
    /// way the request is spent.
    pub(super) fn redirect(&mut self) -> Option<(String, u64)> {
        redirect(&mut self.queues, self.pid).map(|(_, inbox, token)| (inbox, token))
    }

    /// The queue of this server, if any call waits on it.
    pub(super) fn queue(&mut self) -> Option<&mut Queue> {
        self.queues.get_mut(&self.pid)
    }

    /// The token this server took last, 0 with no queue.
    pub(super) fn served(&self) -> u64 {
        self.queues.get(&self.pid).map_or(0, |q| q.served)
    }

    /// Whether no call waits on this server.
    pub(super) fn idle(&self) -> bool {
        !self.queues.contains_key(&self.pid)
    }

    /// The queue goes once its last call does, as the kernel drops it.
    pub(super) fn tidy(&mut self) {
        drop_if_empty(&mut self.queues, self.pid);
    }
}
