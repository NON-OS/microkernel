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

//! IPC under one flooding sender on one core: the inbox of a service as
//! the kernel keeps it (src/ipc/nonos_inbox/inbox/traffic.rs), the byte
//! budget itself (inbox_budget mounts it) and the queue in front of it,
//! first in first out, driven by a scheduler that gives each task one turn
//! a round. A flooder sends until it is refused, every turn; a client calls
//! the service and waits for the answer on an inbox of its own; an input
//! forwarder sends an event every few rounds into the same inbox; the
//! service takes `rate` messages a turn and answers each call. The client's
//! round trip and the age of each event when the service takes it are
//! measured idle, under the flood and once it has drained.
//!
//! The desktop's own input does not pass an inbox: the keyboard and the
//! pointer post into the input ring of the surface registry, which no IPC
//! sender fills (tests.rs holds that to the source), so the forwarder here
//! is the worst case for input that does travel by IPC.

use alloc::collections::VecDeque;

use crate::proofs_2::inbox_budget::budget::{cost, Held, Own, TOTAL_BYTES_MAX};

#[cfg(test)]
mod tests;

/// The groups that send: the flooder, the client and the input forwarder.
pub const FLOODER: u32 = 40;
pub const CLIENT: u32 = 41;
pub const INPUT: u32 = 42;

/// A service inbox: its queue, first in first out, and the budget it is
/// held to, admitted and given back as traffic.rs does.
pub struct Inbox {
    capacity: usize,
    cap: usize,
    msgs: VecDeque<(u32, usize, u64)>,
    held: Held,
    total: usize,
    own: Own,
}

impl Inbox {
    pub fn new(capacity: usize) -> Self {
        Self::with_cap(capacity, TOTAL_BYTES_MAX)
    }

    /// An inbox of `capacity` slots, every inbox together held to `cap`
    /// bytes (total_cap of the heap of the machine).
    pub fn with_cap(capacity: usize, cap: usize) -> Self {
        Self {
            capacity,
            cap,
            msgs: VecDeque::new(),
            held: Held::new(capacity),
            total: 0,
            own: Own::new(),
        }
    }

    /// A message from `sender` carrying `bytes`, sent at round `at`; false
    /// when the inbox refuses it.
    pub fn send(&mut self, sender: u32, bytes: usize, at: u64) -> bool {
        let c = cost(bytes);
        let admitted = self.msgs.len() < self.capacity
            && self.held.admit_with(&mut self.total, self.cap, &mut self.own, sender, false, c);
        if admitted {
            self.msgs.push_back((sender, c, at));
        }
        admitted
    }

    /// The message first in, with the round it was sent at.
    pub fn take(&mut self) -> Option<(u32, u64)> {
        let (sender, c, at) = self.msgs.pop_front()?;
        self.held.release_with(&mut self.total, &mut self.own, sender, false, c);
        Some((sender, at))
    }

    pub fn len(&self) -> usize {
        self.msgs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.msgs.is_empty()
    }

    /// The bytes the messages waiting are charged.
    pub fn bytes(&self) -> usize {
        self.total
    }
}

/// What a run measured, in rounds: each round trip of the client and the
/// age of each input event when the service took it, with the round it was
/// sent at.
#[derive(Debug, Default, Clone)]
pub struct Seen {
    pub trips: Vec<(u64, u64)>,
    pub input: Vec<(u64, u64)>,
    /// Sends of the client or the input forwarder the inbox refused.
    pub refused: usize,
    /// Messages of the flooder the inbox took.
    pub flood: usize,
}

impl Seen {
    /// The trips and the input ages of what was sent in `from..to`.
    pub fn sent_in(&self, from: u64, to: u64) -> (Vec<u64>, Vec<u64>) {
        let pick = |v: &[(u64, u64)]| {
            v.iter().filter(|m| (from..to).contains(&m.0)).map(|m| m.1).collect()
        };
        (pick(&self.trips), pick(&self.input))
    }
}

/// One run: `idle` rounds, then `flood` rounds with the flooder sending,
/// then `after` rounds, the service taking `rate` messages a turn from an
/// inbox of `capacity` slots, the input forwarder sending every `every` rounds.
pub fn run(capacity: usize, rate: usize, every: u64, idle: u64, flood: u64, after: u64) -> Seen {
    let mut inbox = Inbox::new(capacity);
    let mut seen = Seen::default();
    // The client: the round its call was sent at, while it waits; and its
    // own reply inbox, which nobody floods: the round the answer came.
    let (mut calling, mut answered): (Option<u64>, Option<u64>) = (None, None);
    for r in 0..idle + flood + after {
        // The flooder: as many as the inbox takes, small messages.
        if (idle..idle + flood).contains(&r) {
            while inbox.send(FLOODER, 16, r) {
                seen.flood += 1;
            }
        }
        // The client: collect an answer, or call again.
        if let (Some(sent), Some(got)) = (calling, answered) {
            seen.trips.push((sent, got - sent));
            (calling, answered) = (None, None);
        }
        if calling.is_none() {
            if inbox.send(CLIENT, 64, r) {
                calling = Some(r);
            } else {
                seen.refused += 1;
            }
        }
        // The input forwarder.
        if r % every == 0 && !inbox.send(INPUT, 32, r) {
            seen.refused += 1;
        }
        // The service.
        for _ in 0..rate {
            match inbox.take() {
                Some((CLIENT, _)) => answered = Some(r + 1),
                Some((INPUT, at)) => seen.input.push((at, r - at)),
                Some(_) => {}
                None => break,
            }
        }
    }
    seen
}
