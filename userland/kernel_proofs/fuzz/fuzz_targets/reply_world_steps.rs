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

//! The replies, give-ups and deaths of the `reply_world` fuzz target, and
//! the check after every step that the queues are the model's calls.

use crate::model::World;
use crate::pending_reply::on_death;
use crate::pending_reply::served::{direct, redirect};

fn inbox(pid: u32) -> String {
    format!("reply.{pid}")
}

impl World {
    pub(crate) fn answered(&mut self, token: u64, server: u32, how: &str) {
        let c = self.calls.get_mut(&token).expect("a token no call has");
        assert!(c.server == server && c.served && !c.out, "{how} answered {token} unowed");
        c.out = true;
        if self.live(server).next().is_none() {
            self.last.remove(&server);
        }
    }

    /// A direct reply to `caller`: the call the server took last when it is
    /// the caller's and dequeued, else the caller's oldest dequeued call.
    pub(crate) fn reply(&mut self, server: u32, caller: u32) {
        let ok = |c: &crate::model::Call| c.caller == caller && c.served && !c.taken;
        let last = self
            .last
            .get(&server)
            .copied()
            .filter(|t| self.calls.get(t).is_some_and(|c| !c.out && ok(c)));
        let oldest = self.live(server).find(|(_, c)| ok(c)).map(|(t, _)| *t);
        let got = direct(&mut self.queues, server, &inbox(caller));
        assert_eq!(got, last.or(oldest), "the call a reply from {server} to {caller} answers");
        if let Some(t) = got {
            self.answered(t, server, "a direct reply");
        }
    }

    /// A redirect reply: the call the server took last, if still owed.
    pub(crate) fn redirect(&mut self, server: u32) {
        let kept = self.queues.contains_key(&server);
        let last = self.last.get(&server).copied().unwrap_or(0);
        let want = self.calls.get(&last).filter(|c| !c.out && !c.taken && c.server == server);
        let want = want.map(|c| (c.caller, inbox(c.caller), last));
        let got = redirect(&mut self.queues, server);
        assert_eq!(got, want, "the call a redirect reply from {server} answers");
        if kept {
            self.last.insert(server, 0);
        }
        if let Some((_, _, t)) = got {
            self.answered(t, server, "a redirect reply");
        }
    }

    pub(crate) fn death(&mut self, pid: u32) {
        let owed: Vec<_> =
            self.live(pid).filter(|(_, c)| c.caller != pid).map(|(t, c)| (c.caller, *t)).collect();
        assert_eq!(on_death(&mut self.queues, pid, &inbox(pid)), owed, "the calls {pid} owed");
        for c in self.calls.values_mut().filter(|c| c.server == pid || c.caller == pid) {
            c.out = true;
        }
        self.inbox.remove(&pid);
        self.ids.remove(&pid);
        self.last.remove(&pid);
    }

    /// The queues are exactly the model's calls still out, in order.
    pub fn check(&mut self) {
        for server in 10..13 {
            let want: Vec<_> = self
                .live(server)
                .map(|(t, c)| (c.caller, *t, c.request, c.served, c.taken, c.given_up))
                .collect();
            if want.is_empty() {
                self.last.remove(&server);
            }
            let got: Option<Vec<_>> = self.queues.get(&server).map(|q| {
                q.calls
                    .iter()
                    .map(|e| (e.pid, e.token, e.request, e.served, e.taken, e.given_up))
                    .collect()
            });
            assert_eq!(got, (!want.is_empty()).then_some(want.clone()), "the queue of {server}");
            assert!(want.len() <= 64, "{} calls on {server}", want.len());
            for caller in [1, 2, 3, 10] {
                assert!(
                    want.iter().filter(|w| w.0 == caller).count() <= 8,
                    "{caller}'s share of {server}"
                );
            }
        }
        assert!(self.queues.keys().all(|k| (10..13).contains(k)), "a queue for no server");
    }
}
