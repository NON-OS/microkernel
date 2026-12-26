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

//! IPC on one core under many senders: `n` processes each sending to one
//! service, driven by a scheduler that gives each task one turn a round,
//! the senders in order and then the service, which takes one message a
//! turn. Two paths are measured:
//!
//! - an inbox, as ipc_fair keeps it (src/ipc/nonos_inbox/inbox/traffic.rs),
//!   held to the total of a 256 MiB machine: each sender calls and waits
//!   for its answer;
//! - an endpoint of the capability core (core::rendezvous), each sender a
//!   process with one thread that calls through a send copy, the service a
//!   thread that receives and replies.
//!
//! What is measured is how long each call waits, in rounds, from the turn
//! its sender first tried it to the turn the answer reached the sender,
//! and the most each queue held over each stretch of the run.

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use super::cap_core::core_rule::ipc::{ix, Msg};
use super::cap_core::core_rule::life::{open, Held};
use super::cap_core::core_rule::make::{make, CLASS_IPC};
use super::cap_core::core_rule::member::join;
use super::cap_core::core_rule::rendezvous::{poll, receive, reply, send, Now, Polled};
use super::cap_core::core_rule::{Cap, KIND_ENDPOINT};
use super::ipc_fair::Inbox;

#[cfg(test)]
mod tests;

/// The kernel heap of a machine with 256 MiB of memory: the bootstrap heap
/// and the second region, an eighth of the memory and at least 32 MiB.
pub const HEAP_256M: usize = (64 << 20) + (32 << 20);
/// Rounds in one stretch of a run: the most each queue held is kept per
/// stretch, so growth over the run shows.
pub const STRETCH: u64 = 1 << 12;

/// What a run measured.
#[derive(Debug, Clone)]
pub struct Seen {
    pub rounds: u64,
    /// Every finished call's wait in rounds, and how many waited that long.
    pub waits: BTreeMap<u64, u64>,
    /// The longest wait of each sender, and its calls finished.
    pub most: Vec<u64>,
    pub calls: Vec<u64>,
    /// The call each sender still waits on at the end: its age in rounds.
    pub open: Vec<u64>,
    /// Sends the inbox or the core refused.
    pub refused: u64,
    /// The most messages or threads queued, and the most bytes or entries
    /// held, in each stretch.
    pub queued: Vec<usize>,
    pub held: Vec<usize>,
}

impl Seen {
    fn new(n: usize) -> Self {
        Self {
            rounds: 0,
            waits: BTreeMap::new(),
            most: vec![0; n],
            calls: vec![0; n],
            open: vec![0; n],
            refused: 0,
            queued: Vec::new(),
            held: Vec::new(),
        }
    }

    fn done(&mut self, s: usize, wait: u64) {
        *self.waits.entry(wait).or_insert(0) += 1;
        self.most[s] = self.most[s].max(wait);
        self.calls[s] += 1;
    }

    fn note(&mut self, r: u64, queued: usize, held: usize) {
        let k = (r / STRETCH) as usize;
        if self.queued.len() <= k {
            self.queued.resize(k + 1, 0);
            self.held.resize(k + 1, 0);
        }
        self.queued[k] = self.queued[k].max(queued);
        self.held[k] = self.held[k].max(held);
    }

    /// The median of every finished call's wait.
    pub fn median(&self) -> u64 {
        let all: u64 = self.waits.values().sum();
        let mut seen = 0;
        for (w, c) in &self.waits {
            seen += c;
            if seen * 2 > all {
                return *w;
            }
        }
        0
    }

    /// The longest any sender waited, finished or not.
    pub fn worst(&self) -> u64 {
        self.most.iter().chain(&self.open).copied().max().unwrap_or(0)
    }
}

/// `n` senders calling one service through an inbox of `capacity` slots,
/// every inbox together held to `cap` bytes, while `keep(round)` holds.
pub fn inbox_calls(
    n: usize,
    capacity: usize,
    cap: usize,
    mut keep: impl FnMut(u64) -> bool,
) -> Seen {
    let mut inbox = Inbox::with_cap(capacity, cap);
    let mut seen = Seen::new(n);
    // Per sender: the round it first tried the call it is on, whether the
    // inbox took it, and the round its answer arrives once the service has.
    let mut tried: Vec<Option<u64>> = vec![None; n];
    let mut queued = vec![false; n];
    let mut answer: Vec<Option<u64>> = vec![None; n];
    let mut r = 0;
    while keep(r) {
        for s in 0..n {
            if let (Some(t), Some(a)) = (tried[s], answer[s]) {
                if a > r {
                    continue;
                }
                seen.done(s, a - t);
                (tried[s], answer[s]) = (None, None);
            }
            if queued[s] {
                continue;
            }
            let t = *tried[s].get_or_insert(r);
            if inbox.send(group(s), 64, t) {
                queued[s] = true;
            } else {
                seen.refused += 1;
            }
        }
        if let Some((g, t)) = inbox.take() {
            let s = (g - group(0)) as usize;
            debug_assert_eq!(tried[s], Some(t));
            (queued[s], answer[s]) = (false, Some(r + 1));
        }
        seen.note(r, inbox.len(), inbox.bytes());
        r += 1;
    }
    seen.rounds = r;
    for (open, since) in seen.open.iter_mut().zip(&tried).take(n) {
        *open = since.map_or(0, |t| r - t);
    }
    seen
}

/// The thread group sender `s` sends as.
pub fn group(s: usize) -> u32 {
    100 + s as u32
}

/// The service process, its key and its thread.
const S: u32 = 1;
const KS: usize = 0x5000;
const ST: u32 = 2;

/// The process of sender `s`, its key and its thread.
fn sender(s: usize) -> (u32, usize, u32) {
    let p = 10 + 2 * s as u32;
    (p, 0xC000 + s, p + 1)
}

fn msg(w: u64) -> Msg {
    let mut m = Msg::EMPTY;
    m.words[0] = w;
    m.len = 8;
    m
}

/// The service made an endpoint at its slot 1, and every sender holds a
/// send copy of it at its slot 1, badged with its number.
pub fn endpoint_world(n: usize) -> (Held, u64) {
    let mut h = Held::new(0, 0);
    open(&mut h, S, KS, 1 << CLASS_IPC, 8);
    join(&mut h, S, KS, ST);
    let id = make(&mut h, S, KS, KIND_ENDPOINT, 1).unwrap();
    for s in 0..n {
        let (p, k, t) = sender(s);
        open(&mut h, p, k, 1 << CLASS_IPC, 8);
        join(&mut h, p, k, t);
        h.tables[p as usize].slots[1] = Some(Cap {
            object: id,
            kind: KIND_ENDPOINT,
            class: CLASS_IPC,
            rights: 1,
            badge: s as u64,
            parent: None,
            born: 0,
        });
    }
    (h, id)
}

/// The threads waiting on the endpoint `id`.
fn waiting(h: &Held, id: u64) -> usize {
    let mut n = 0;
    let mut at = h.ipc.queues[ix(id)].head;
    while let Some(t) = at {
        n += 1;
        at = h.ipc.next[t as usize];
    }
    n
}

/// `n` senders calling one service through an endpoint, while
/// `keep(round)` holds. What the core holds is measured as the entries of
/// its per-thread tables.
pub fn endpoint_calls(n: usize, mut keep: impl FnMut(u64) -> bool) -> (Seen, Held) {
    let (mut h, id) = endpoint_world(n);
    let mut seen = Seen::new(n);
    let mut since: Vec<Option<u64>> = vec![None; n];
    // The service: whether it waits in a receive, and whether it holds a
    // call it owes a reply.
    let (mut receiving, mut owes) = (false, false);
    let mut r = 0;
    while keep(r) {
        for (s, at) in since.iter_mut().enumerate() {
            let (p, k, t) = sender(s);
            if let Some(t0) = *at {
                match poll(&mut h, p, k, t) {
                    Polled::Done(Some(_)) => {
                        seen.done(s, r - t0);
                        *at = None;
                    }
                    Polled::Pending => continue,
                    other => panic!("sender {s}: {other:?}"),
                }
            }
            match send(&mut h, p, k, t, 1, msg(s as u64), true, 0) {
                Ok(w) if w.now == Now::Wait => *at = Some(r),
                other => {
                    seen.refused += 1;
                    debug_assert!(false, "sender {s}: {other:?}");
                }
            }
        }
        if owes {
            reply(&mut h, S, KS, ST, msg(0)).unwrap();
            owes = false;
        }
        if receiving {
            match poll(&mut h, S, KS, ST) {
                Polled::Done(Some(_)) => (receiving, owes) = (false, true),
                Polled::Pending => {}
                other => panic!("service: {other:?}"),
            }
        } else {
            match receive(&mut h, S, KS, ST, 1, 0).unwrap().now {
                Now::Done(Some(_)) => owes = true,
                Now::Wait => receiving = true,
                Now::Done(None) => panic!("service: a receive with no message"),
            }
        }
        seen.note(r, waiting(&h, id), held(&h));
        r += 1;
    }
    seen.rounds = r;
    for (s, at) in since.iter().enumerate() {
        seen.open[s] = at.map_or(0, |t| r - t);
    }
    (seen, h)
}

/// The entries the core keeps per process and per thread.
pub fn held(h: &Held) -> usize {
    h.tables.len()
        + h.members.iter().map(Vec::len).sum::<usize>()
        + h.ipc.th.len()
        + h.ipc.queues.len()
}
