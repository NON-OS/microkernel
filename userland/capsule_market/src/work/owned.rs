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
//! The OWNED of the meter answers in the work cache: which listing to ask about
//! next, and its answer kept. Pure.

use nonos_payment_proto::OwnedReply;

use super::cache::{OwnedRow, Read, WorkCache, WorkKey, WORK_MAX, WORK_QUEUE_MAX};

impl WorkCache {
    pub(super) fn want_owned(&mut self, key: WorkKey) {
        let queued = self.owned_queue.contains(&key);
        if !queued && self.owned_queue.len() < WORK_QUEUE_MAX {
            self.owned_queue.push(key);
        }
    }

    /// The next listing to ask the meter about, taken from the queue.
    pub fn next_owned(&mut self) -> Option<WorkKey> {
        (!self.owned_queue.is_empty()).then(|| self.owned_queue.remove(0))
    }

    /// The answer of the meter at `now`: None for a listing it did not buy. An
    /// order it names is read from the chain next.
    pub fn put_owned(&mut self, key: WorkKey, reply: Option<OwnedReply>, now: u64) {
        self.owned.retain(|r| r.key != key);
        if self.owned.len() >= WORK_MAX {
            let oldest = self.owned.iter().enumerate().min_by_key(|(_, r)| r.asked_at);
            if let Some((i, _)) = oldest {
                self.owned.remove(i);
            }
        }
        self.owned.push(OwnedRow { key, reply, asked_at: now });
        if let Some(r) = reply {
            self.want(Read::Order((key.0, r.order_id)));
        }
    }
}
