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

//! Who watches what: finding a watch or a waiter, WATCH and UNWATCH, and
//! letting go of waiters no watch names.

use super::types::{Refused, Waiter, Watch, Watches, INTEREST, UNASKED};

impl<K: Copy + Eq, const CAP: usize> Watches<K, CAP> {
    pub(in super::super) fn find(&self, key: K) -> Option<usize> {
        self.watches.iter().position(|w| w.is_some_and(|w| w.key == key))
    }

    pub(in super::super) fn waiter(&mut self, tid: u32) -> Option<&mut Waiter> {
        self.waiters.iter_mut().flatten().find(|w| w.tid == tid)
    }

    fn ensure_waiter(&mut self, tid: u32) -> Result<(), Refused> {
        if self.waiter(tid).is_some() {
            return Ok(());
        }
        let slot = self.waiters.iter_mut().find(|w| w.is_none()).ok_or(Refused::Full)?;
        *slot = Some(Waiter { tid, outstanding: None });
        Ok(())
    }

    /// Forget waiters no watch names any more, a doorbell out or not. Kept
    /// alive for its ARM, a waiter with nothing watched would let a client
    /// fill every slot with threads that never ARM; dropped, its late ARM is
    /// only stale, and the one counter means its number is never reused.
    pub(in super::super) fn drop_idle_waiters(&mut self) {
        let watches = &self.watches;
        for slot in self.waiters.iter_mut() {
            if let Some(w) = slot {
                if !watches.iter().flatten().any(|x| x.waiter == w.tid) {
                    *slot = None;
                }
            }
        }
    }

    /// WATCH `key` for `interest`, telling `waiter` with `token`; `level` is
    /// the socket readiness now, which the reply hands back. A second WATCH
    /// on the same socket replaces the first.
    pub fn watch(
        &mut self,
        key: K,
        interest: u8,
        token: u64,
        waiter: u32,
        level: u8,
    ) -> Result<u8, Refused> {
        if interest & INTEREST == 0 || interest & !INTEREST != 0 {
            return Err(Refused::BadInterest);
        }
        let at = match self.find(key) {
            Some(i) => i,
            None => self.watches.iter().position(|w| w.is_none()).ok_or(Refused::Full)?,
        };
        self.ensure_waiter(waiter)?;
        self.watches[at] = Some(Watch {
            key,
            token,
            waiter,
            interest,
            armed: interest & !level,
            pending: 0,
            inflight: 0,
            last: level,
            hup_told: level & UNASKED != 0,
        });
        self.drop_idle_waiters();
        Ok(level)
    }

    /// UNWATCH, or the socket closed: nothing more is told about it, and
    /// anything fired and not yet handed over is dropped with it.
    pub fn unwatch(&mut self, key: K) -> bool {
        let Some(i) = self.find(key) else { return false };
        self.watches[i] = None;
        self.drop_idle_waiters();
        true
    }
}
