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

//! The world of the `reply_world` fuzz target: the pending queues the rules
//! keep, each server's inbox, and a model of every call, stepped together.

use std::collections::{BTreeMap, VecDeque};

use crate::pending_reply::entry::Entry;
use crate::pending_reply::queue::{drop_if_empty, Queues};
use crate::pending_reply::served::dequeued;
use crate::pending_reply::share::admits;

/// One call as the model holds it.
pub(crate) struct Call {
    pub(crate) caller: u32,
    pub(crate) server: u32,
    pub(crate) request: u64,
    pub(crate) served: bool,
    pub(crate) taken: bool,
    pub(crate) given_up: bool,
    /// Out of its server's queue: answered, spent or gone with a death.
    pub(crate) out: bool,
}

#[derive(Default)]
pub struct World {
    pub(crate) queues: Queues,
    pub(crate) inbox: BTreeMap<u32, VecDeque<u64>>,
    pub(crate) calls: BTreeMap<u64, Call>,
    /// The token each server took last, while its queue is kept.
    pub(crate) last: BTreeMap<u32, u64>,
    pub(crate) ids: BTreeMap<u32, u64>,
    next_token: u64,
}

fn reply_inbox(pid: u32) -> String {
    format!("reply.{pid}")
}

impl World {
    pub(crate) fn live(&self, server: u32) -> impl Iterator<Item = (&u64, &Call)> {
        self.calls.iter().filter(move |(_, c)| c.server == server && !c.out)
    }

    pub fn step(&mut self, op: u8, arg: u8) {
        // Server 10 is a caller too, so a server may call itself.
        let caller = [1, 2, 3, 10][usize::from(arg & 3)];
        let server = 10 + u32::from(arg >> 2 & 3) % 3;
        match op % 9 {
            0 | 1 => self.call(caller, server),
            2 => self.inbox.entry(server).or_default().push_back(0),
            3 | 4 => self.receive(server),
            5 => self.reply(server, caller),
            6 => self.redirect(server),
            7 => self.reply_to(server, u64::from(arg >> 4)),
            _ => match arg >> 4 {
                0..=7 => self.give_up(u64::from(arg >> 2)),
                8..=11 => self.deliver(),
                _ => self.death(if arg & 1 == 0 { caller } else { server }),
            },
        }
    }

    fn call(&mut self, caller: u32, server: u32) {
        let queued = self.live(server).count();
        let mine = self.live(server).filter(|(_, c)| c.caller == caller).count();
        let q = self.queues.entry(server).or_default();
        assert_eq!(q.calls.len(), queued, "the queue of {server} and its calls");
        if !admits(q.calls.len(), mine) {
            assert!(queued >= 64 || mine >= 8, "a call refused with room");
            drop_if_empty(&mut self.queues, server);
            return;
        }
        self.next_token += 1;
        let id = self.ids.entry(server).or_insert(0);
        *id += 1;
        let (token, request) = (self.next_token, *id);
        q.calls.push_back(Entry::new(caller, reply_inbox(caller), token, request));
        self.inbox.entry(server).or_default().push_back(token);
        let call = Call {
            caller,
            server,
            request,
            served: false,
            taken: false,
            given_up: false,
            out: false,
        };
        self.calls.insert(token, call);
    }

    fn receive(&mut self, server: u32) {
        let Some(token) = self.inbox.get_mut(&server).and_then(|i| i.pop_front()) else { return };
        let request = dequeued(&mut self.queues, server, token);
        let kept = self.queues.contains_key(&server);
        if kept {
            self.last.insert(server, token);
        }
        let owed = self.calls.get_mut(&token).filter(|c| !c.out && c.server == server);
        match owed {
            Some(c) => {
                c.served = true;
                assert_eq!(request, c.request, "the request id of a call taken");
            }
            None => assert_eq!(request, 0, "a request id for no call"),
        }
    }
}
