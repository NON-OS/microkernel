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
//! The watch table as this stack drives it, with the stack itself left
//! out: levels come from `level_of` and doorbells leave through `send`,
//! so net_core_proofs runs every path with levels and a mailbox of its own.

use alloc::vec::Vec;

use super::doorbell::encode;
use super::key::Watched;
use super::table::{Ready, Refused, Watches};

pub struct Hop<const CAP: usize> {
    watches: Watches<Watched, CAP>,
    /// Waiters whose doorbell could not be sent (their inbox was full):
    /// rung again on the next sweep, since nothing new may fire for them.
    retry: Vec<u32>,
}

impl<const CAP: usize> Hop<CAP> {
    pub const fn new() -> Self {
        Self { watches: Watches::new(), retry: Vec::new() }
    }

    /// WATCH `key` for `waiter`, at `level` now: the level, as the reply.
    pub fn watch(
        &mut self,
        key: Watched,
        interest: u8,
        token: u64,
        waiter: u32,
        level: u8,
    ) -> Result<u8, Refused> {
        self.watches.watch(key, interest, token, waiter, level)
    }

    /// Stop watching `key`: its owner closed it, or a new object took its
    /// handle and must not inherit an old watch.
    pub fn unwatch(&mut self, key: Watched) {
        self.watches.unwatch(key);
    }

    /// Drop every watch `gone` names.
    pub fn forget(&mut self, gone: impl Fn(&Watched) -> bool) {
        self.watches.forget(gone);
    }

    /// Whether anything is watched or owed a retry: a sweep with neither
    /// has nothing to do.
    pub fn idle(&self) -> bool {
        self.watches.watching() == 0 && self.retry.is_empty()
    }

    /// Read every watched object's level, and ring each waiter a rise made
    /// due, or whose last doorbell could not be sent. `buf` holds one
    /// doorbell; `send` says whether it was delivered.
    pub fn sweep(
        &mut self,
        mut level_of: impl FnMut(Watched) -> u8,
        port: u32,
        buf: &mut [u8],
        mut send: impl FnMut(u32, &[u8]) -> bool,
    ) {
        let mut due = core::mem::take(&mut self.retry);
        for i in 0..CAP {
            let Some(key) = self.watches.key_at(i) else { continue };
            if let Some(tid) = self.watches.observe_level(key, level_of(key)) {
                if !due.contains(&tid) {
                    due.push(tid);
                }
            }
        }
        for tid in due {
            self.ring(tid, port, buf, &mut send);
        }
    }

    fn ring(
        &mut self,
        tid: u32,
        port: u32,
        buf: &mut [u8],
        send: &mut impl FnMut(u32, &[u8]) -> bool,
    ) {
        let mut out = [Ready { token: 0, bits: 0 }; CAP];
        let Some((seq, n, more)) = self.watches.harvest(tid, CAP, &mut out) else { return };
        let sent =
            encode(port, seq, more, &out[..n], buf).is_some_and(|len| send(tid, &buf[..len]));
        if !sent {
            // Not delivered: what it carried goes back to pending and
            // nothing stays outstanding, so the next sweep tries again.
            let _ = self.watches.arm(tid, 0);
            if !self.retry.contains(&tid) {
                self.retry.push(tid);
            }
        }
    }

    /// ARM(seq) from `tid`: the reply, a doorbell under seq 0 of what
    /// `tid` has yet to be told, written into `buf`; its length.
    pub fn arm(&mut self, tid: u32, seq: u64, port: u32, buf: &mut [u8]) -> usize {
        let _ = self.watches.arm(tid, seq);
        let mut out = [Ready { token: 0, bits: 0 }; CAP];
        let (n, more) = self.watches.take(tid, CAP, &mut out);
        encode(port, 0, more, &out[..n], buf).unwrap_or(0)
    }
}

impl<const CAP: usize> Default for Hop<CAP> {
    fn default() -> Self {
        Self::new()
    }
}
