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

//! Readiness told: a level observed, the bits it fires handed out by an
//! ARM reply or a doorbell, and the ARM that settles a doorbell.

use super::types::{Armed, Ready, Watches, UNASKED};

impl<K: Copy + Eq, const CAP: usize> Watches<K, CAP> {
    /// The service learned `key` readiness is `level`. Returns the waiter
    /// to send a doorbell to now, if this made one due.
    pub fn observe(&mut self, key: K, level: u8) -> Option<u32> {
        let i = self.find(key)?;
        let w = self.watches[i].as_mut()?;
        let mut fire = w.armed & level;
        if level & UNASKED != 0 && !w.hup_told {
            fire |= level & UNASKED;
            w.hup_told = true;
        }
        if fire == 0 {
            return None;
        }
        w.armed &= !fire;
        w.pending |= fire;
        let tid = w.waiter;
        let due = self.waiter(tid).is_some_and(|x| x.outstanding.is_none());
        due.then_some(tid)
    }

    /// Move up to `max` of `tid` ready sockets into `out`, slot order:
    /// how many, and whether more are left behind. For the reply of an ARM,
    /// which reaches the caller or fails its call: handed over for good.
    pub fn take(&mut self, tid: u32, max: usize, out: &mut [Ready]) -> (usize, bool) {
        self.move_out(tid, max, out, false)
    }

    /// `take`, but for a doorbell: the bits stay in flight until its ARM.
    fn move_out(&mut self, tid: u32, max: usize, out: &mut [Ready], keep: bool) -> (usize, bool) {
        let cap = max.min(out.len());
        let mut n = 0;
        for w in self.watches.iter_mut().flatten().filter(|w| w.waiter == tid) {
            if w.pending == 0 {
                continue;
            }
            if n == cap {
                return (n, true);
            }
            out[n] = Ready { token: w.token, bits: w.pending };
            if keep {
                w.inflight |= w.pending;
            }
            w.pending = 0;
            n += 1;
        }
        (n, false)
    }

    /// The worth of a doorbell for `tid`: the sequence number it goes under, the
    /// entries in `out`, and whether more are left. None when nothing is
    /// ready or one is already outstanding; an empty harvest takes no number.
    pub fn harvest(
        &mut self,
        tid: u32,
        max: usize,
        out: &mut [Ready],
    ) -> Option<(u64, usize, bool)> {
        if self.waiter(tid)?.outstanding.is_some() {
            return None;
        }
        let (n, more) = self.move_out(tid, max, out, true);
        if n == 0 {
            return None;
        }
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1).max(1);
        self.waiter(tid)?.outstanding = Some(seq);
        Some((seq, n, more))
    }

    /// ARM(seq) from `tid` itself (the service passes the sender, which the
    /// kernel stamps, so no thread arms another): the doorbell `seq`
    /// arrived, or, naming anything else, the client has lost track and
    /// whatever was in flight is handed over again. Either way the next
    /// doorbell may go, and the caller answers with `take`. A seq is never
    /// reused, so a stale one can never vouch for a newer doorbell; at worst
    /// a doorbell still queued is told twice, which a client drops as a
    /// spurious wake.
    pub fn arm(&mut self, tid: u32, seq: u64) -> Armed {
        let Some(w) = self.waiter(tid) else { return Armed::Unknown };
        let acked = w.outstanding == Some(seq);
        w.outstanding = None;
        for x in self.watches.iter_mut().flatten().filter(|x| x.waiter == tid) {
            if !acked {
                x.pending |= x.inflight;
            }
            x.inflight = 0;
        }
        if acked {
            Armed::Acked
        } else {
            Armed::Resent
        }
    }
}
