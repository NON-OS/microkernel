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

//! Threads' IPC state, messages and the endpoint rights.

use alloc::vec;
use alloc::vec::Vec;

use super::super::types::{Handle, Pid};

/// The rights of an endpoint capability: send through it, receive through it,
/// and carry capabilities with a send (IPC transfer).
pub const RIGHT_SEND: u16 = 1 << 0;
pub const RIGHT_RECV: u16 = 1 << 1;
pub const RIGHT_GRANT: u16 = 1 << 2;

/// The low bits of an object id are its index into the objects of the kernel,
/// queues and words; the bits above are its generation (core::objects).
pub const OBJ_INDEX_BITS: u32 = 16;

/// The index of object `object`.
pub fn ix(object: u64) -> usize {
    (object & ((1 << OBJ_INDEX_BITS) - 1)) as usize
}

/// The table of a thread that has not started or has ended: no pid, so no
/// table is ever open at it.
pub const NO_TABLE: Pid = Pid::MAX;

/// Words a message carries in registers: 64 bytes.
pub const MSG_WORDS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Msg {
    pub words: [u64; MSG_WORDS],
    pub len: u8,
}

impl Msg {
    pub const EMPTY: Msg = Msg { words: [0; MSG_WORDS], len: 0 };
}

/// The IPC state of a thread, as `Formal.Cap.TState`. A blocked thread records
/// the slot it blocked through, so a revoke that clears it can cancel it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TState {
    Running,
    SendBlocked { ep: u64, h: Handle, badge: u64, msg: Msg, call: bool },
    /// `land` is the slot a capability sent with Grant lands in, 0 for none.
    RecvBlocked { ep: u64, h: Handle, land: Handle },
    ReplyWait { server: Pid },
}

/// What a receiver is handed: the badge and the message. `from` is the
/// the pid of the sender, kept for the record; the receiver is told only the badge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Delivered {
    pub from: Pid,
    pub badge: u64,
    pub msg: Msg,
}

/// The threads waiting on one endpoint, first to block at `head`, linked
/// through `Ipc::next`. They are all senders or all receivers: a send that
/// finds a receiver waiting is delivered, and so is a receive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Queue {
    pub head: Option<Pid>,
    pub tail: Option<Pid>,
}

/// Every thread IPC state and the queue of every endpoint, by endpoint object
/// id. A thread acts on the table of its process: `space[t]` is the table thread
/// `t` uses, its own pid for the first thread of a process, set only when the
/// thread starts (`life::open`, `member::join`) and `NO_TABLE` once it
/// ends, so a reused tid never acts on the table of its predecessor. A send or receive does the same work however many threads exist.
pub struct Ipc {
    pub th: Vec<TState>,
    pub space: Vec<Pid>,
    pub next: Vec<Option<Pid>>,
    pub queues: Vec<Queue>,
    pub inbox: Vec<Option<Delivered>>,
    pub reply_to: Vec<Option<Pid>>,
}

impl Ipc {
    /// `pids` threads, all running, and `endpoints` endpoints, none waited on.
    pub fn new(pids: usize, endpoints: usize) -> Ipc {
        Ipc {
            th: vec![TState::Running; pids],
            space: (0..pids as Pid).collect(),
            next: vec![None; pids],
            queues: vec![Queue { head: None, tail: None }; endpoints],
            inbox: vec![None; pids],
            reply_to: vec![None; pids],
        }
    }

    /// Room for pid `p`: every per-pid table grows to hold it, the new
    /// pids running with nothing delivered.
    pub fn reach(&mut self, p: Pid) {
        let n = p as usize + 1;
        if self.th.len() < n {
            self.space.resize(n, NO_TABLE);
            self.th.resize(n, TState::Running);
            self.next.resize(n, None);
            self.inbox.resize(n, None);
            self.reply_to.resize(n, None);
        }
    }

    /// `p` as a new thread finds it: running, nothing delivered, no reply
    /// owed, on no queue. Its table is set by whoever starts it.
    pub fn reset(&mut self, p: Pid) {
        self.reach(p);
        let i = p as usize;
        self.th[i] = TState::Running;
        self.next[i] = None;
        self.inbox[i] = None;
        self.reply_to[i] = None;
    }

    /// The table thread `t` acts on; `NO_TABLE` for a thread that has not
    /// started or has ended.
    pub fn space_of(&self, t: Pid) -> Pid {
        self.space.get(t as usize).copied().unwrap_or(NO_TABLE)
    }

    pub(super) fn running(&self, p: Pid) -> bool {
        (p as usize) < self.th.len() && self.th[p as usize] == TState::Running
    }
}

/// Why a call changed nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IpcError {
    NotRunning,
    BadHandle,
    Empty,
    NotEndpoint,
    NotNotification,
    NoRight,
    OwesReply,
    NoCaller,
    /// A transfer found no receiver waiting on the endpoint.
    NoReceiver,
    /// The receiver named no landing slot, or the capability cannot land
    /// there (class not admitted, slot invalid or full).
    NoLanding,
    ClockExhausted,
}

/// How a send ended: delivered to a waiting receiver, or blocked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    Delivered { to: Pid },
    Blocked,
}

/// How a receive ended: took the message of a waiting sender, or blocked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Received {
    Took { from: Pid },
    Blocked,
}
