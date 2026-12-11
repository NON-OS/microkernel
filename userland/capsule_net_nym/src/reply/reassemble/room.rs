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

//! Room kept: sets gone quiet or heard from least recently abandoned, the
//! sets recently finished remembered so a late copy is known, and every set
//! of an owner that closed let go.

use super::types::{Reassembly, MAX_PENDING, PENDING_BYTES_MAX, RECENT_DONE, STALE_MS};

impl Reassembly {
    /// Abandon sets that have heard nothing for too long.
    pub(super) fn sweep(&mut self, now_ms: i64) {
        let mut freed = 0usize;
        self.pending.retain(|a| {
            let keep = now_ms.saturating_sub(a.touched_ms) <= STALE_MS;
            if !keep {
                freed = freed.saturating_add(a.bytes);
            }
            keep
        });
        self.bytes = self.bytes.saturating_sub(freed);
    }

    /// Abandon the sets heard from least recently, other than `keep`, until
    /// `need` more bytes fit and, for a new set, there is a slot to put it in.
    pub(super) fn make_room(&mut self, keep: Option<(u64, i32)>, need: usize) {
        loop {
            let crowded = keep.is_none() && self.pending.len() >= MAX_PENDING;
            let heavy = self.bytes.saturating_add(need) > PENDING_BYTES_MAX;
            if !crowded && !heavy {
                return;
            }
            let mut oldest: Option<usize> = None;
            for (i, a) in self.pending.iter().enumerate() {
                if Some((a.owner, a.set_id)) == keep {
                    continue;
                }
                if oldest.is_none_or(|o| a.touched_ms < self.pending[o].touched_ms) {
                    oldest = Some(i);
                }
            }
            let Some(oldest) = oldest else { return };
            let gone = self.pending.remove(oldest);
            self.bytes = self.bytes.saturating_sub(gone.bytes);
        }
    }

    pub(super) fn recently_done(&self, set: (u64, i32)) -> bool {
        self.done[..self.done_len].contains(&set)
    }

    pub(super) fn remember_done(&mut self, set: (u64, i32)) {
        self.done[self.done_next] = set;
        self.done_next = (self.done_next + 1) % RECENT_DONE;
        if self.done_len < RECENT_DONE {
            self.done_len += 1;
        }
    }

    /// Let go of every set held for `owner`, whose session closed, and say
    /// how many went. Its serial is never handed out again, so nothing
    /// arriving later can join what was held for it.
    pub fn forget(&mut self, owner: u64) -> usize {
        let before = self.pending.len();
        let mut freed = 0usize;
        self.pending.retain(|a| {
            if a.owner != owner {
                return true;
            }
            freed = freed.saturating_add(a.bytes);
            false
        });
        self.bytes = self.bytes.saturating_sub(freed);
        before - self.pending.len()
    }
}
