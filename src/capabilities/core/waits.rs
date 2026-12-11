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
//! Which thread of a process is inside an endpoint call, and which threads
//! wait on a notification. The IPC state of the core is per process, as
//! `Formal.Cap` is (`Ipc.th : Pid → TState`): one thread of a process at
//! a time sends, calls or receives, and while it is blocked the process
//! makes no other call the specification would refuse a blocked process.
//! The kernel wakes the thread recorded here.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use super::ipc::IpcError;
use super::types::{CapError, Handle, Pid};

/// Why a call through `Held` changed nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    Cap(CapError),
    Ipc(IpcError),
    /// Another thread of the process is inside an endpoint call.
    Busy,
}

/// The endpoint call a thread is inside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    Send,
    Call,
    Receive,
}

pub struct Waits {
    /// For each process, the thread inside an endpoint call and the call.
    pub actor: Vec<Option<(Pid, Op)>>,
    /// For each process blocked in a send: a receiver took the message.
    /// A send that runs again without it was cancelled.
    pub taken: Vec<bool>,
    /// For each process, the slot a capability carried with the message it
    /// was handed landed in, 0 for none.
    pub landed: Vec<Handle>,
    /// The threads waiting on each notification, by object index.
    pub note: Vec<Vec<Pid>>,
    /// The notification index each waiting thread is listed under.
    pub listed: BTreeMap<Pid, usize>,
}

impl Waits {
    pub fn new() -> Waits {
        Waits { actor: Vec::new(), taken: Vec::new(), landed: Vec::new(), note: Vec::new(), listed: BTreeMap::new() }
    }

    /// Room for process `p`.
    pub fn reach(&mut self, p: Pid) {
        let n = p as usize + 1;
        if self.actor.len() < n {
            self.actor.resize(n, None);
            self.taken.resize(n, false);
            self.landed.resize(n, 0);
        }
    }

    /// The thread inside an endpoint call for process `p`, if any.
    pub fn thread(&self, p: Pid) -> Option<Pid> {
        self.actor.get(p as usize).copied().flatten().map(|(t, _)| t)
    }

    /// Nothing recorded for process `p`.
    pub fn clear(&mut self, p: Pid) {
        if let Some(a) = self.actor.get_mut(p as usize) {
            *a = None;
            self.taken[p as usize] = false;
            self.landed[p as usize] = 0;
        }
    }

    /// List `tid` as waiting on notification index `i`.
    pub fn list(&mut self, i: usize, tid: Pid) {
        self.unlist(tid);
        if self.note.len() <= i {
            self.note.resize(i + 1, Vec::new());
        }
        self.note[i].push(tid);
        self.listed.insert(tid, i);
    }

    /// `tid` waits on no notification.
    pub fn unlist(&mut self, tid: Pid) {
        if let Some(i) = self.listed.remove(&tid) {
            self.note[i].retain(|&t| t != tid);
        }
    }

    /// Every thread waiting on notification index `i`, unlisted.
    pub fn take_note(&mut self, i: usize) -> Vec<Pid> {
        let all = match self.note.get_mut(i) {
            Some(v) => core::mem::take(v),
            None => Vec::new(),
        };
        for t in &all {
            self.listed.remove(t);
        }
        all
    }
}
