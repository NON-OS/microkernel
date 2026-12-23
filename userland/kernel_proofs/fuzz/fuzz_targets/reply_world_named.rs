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

//! The named replies and give-ups of the `reply_world` fuzz target, each
//! held to the model's calls.

use crate::model::World;
use crate::pending_reply::give_up_rule::{done, mark_given_up, take, GiveUp};
use crate::pending_reply::queue::drop_if_empty;
use crate::pending_reply::served_rule::named_at;

impl World {
    /// MkIpcReplyTo, as take_named.rs takes its call: held for delivery,
    /// or spent when its caller gave up.
    pub(crate) fn reply_to(&mut self, server: u32, request: u64) {
        let want = self.live(server).find(|(_, c)| c.served && !c.taken && c.request == request);
        let want = want.map(|(t, c)| (*t, c.given_up));
        let got = self.queues.get_mut(&server).and_then(|q| {
            let at = named_at(q.calls.iter(), request)?;
            let e = &mut q.calls[at];
            Some(match take(e) {
                true => (e.token, false),
                false => (q.calls.remove(at).map(|e| e.token).unwrap(), true),
            })
        });
        drop_if_empty(&mut self.queues, server);
        assert_eq!(got, want, "the call request {request} of {server} names");
        match got {
            Some((t, true)) => self.calls.get_mut(&t).unwrap().out = true,
            Some((t, false)) => self.calls.get_mut(&t).unwrap().taken = true,
            None => {}
        }
    }

    /// The oldest answer being delivered lands, as delivered() takes it.
    pub(crate) fn deliver(&mut self) {
        let Some((&t, c)) = self.calls.iter().find(|(_, c)| c.taken && !c.out) else { return };
        let (server, request) = (c.server, c.request);
        if let Some(q) = self.queues.get_mut(&server) {
            done(&mut q.calls, request);
        }
        drop_if_empty(&mut self.queues, server);
        self.answered(t, server, "a named reply");
    }

    pub(crate) fn give_up(&mut self, token: u64) {
        let Some(c) = self.calls.get(&token) else { return };
        let server = c.server;
        let want = match (c.out, c.taken) {
            (true, _) => GiveUp::Gone,
            (false, true) => GiveUp::Delivering,
            (false, false) => GiveUp::Marked,
        };
        let got = match self.queues.get_mut(&server) {
            Some(q) => mark_given_up(q.calls.iter_mut(), token),
            None => GiveUp::Gone,
        };
        assert_eq!(got, want, "a give-up of {token}");
        if want == GiveUp::Marked {
            self.calls.get_mut(&token).unwrap().given_up = true;
        }
    }
}
