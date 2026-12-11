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

//! Who waits on which socket, and what each has yet to be told.
//!
//! The service is the only writer, and every operation is a plain function
//! of the table and its arguments, so sockets_proofs drives it with any
//! sequence a client and the transports could produce.
//!
//! Both hops of the push mount this file (net.core keyed by its own
//! handles, net.sockets by socket); what only one of them uses lives in a
//! file beside it that only that one mounts (rearm.rs and waiter_gone.rs
//! for net.sockets, sweep.rs for net.core), so neither compiles code it
//! never calls.
//!
//! The rules, one per field:
//! - `armed`: the directions a rise in readiness must be reported for.
//!   WATCH arms the directions not already ready (its reply told the client
//!   the current level); an op answering E_AGAIN in a direction re-arms it.
//! - `pending`: bits fired and not yet handed to the client.
//! - `inflight`: bits sent in the doorbell outstanding, kept until its ARM
//!   says it arrived. A doorbell that lands while its thread waits on a
//!   the reply of the call is dropped by the kernel with every other uncorrelated
//!   message, so delivery is never taken on trust: an ARM naming any other
//!   seq (the client lost the doorbell and does not know it) hands those
//!   bits back, and nothing fired is ever lost.
//! - `hup_told`: HUP and ERR are reported unasked, each once.
//! - A waiter has at most one doorbell outstanding; the next goes only after
//!   its ARM, so the inbox of a waiter holds at most one doorbell from here.

/// Readable: a recv would return data, or a listener has a connection.
pub const READ: u8 = 0x01;
/// Writable: a send would be taken, or a connect has completed.
pub const WRITE: u8 = 0x02;
/// The peer has finished, or the connection is gone: reported unasked.
pub const HUP: u8 = 0x04;
/// The socket failed: reported unasked.
pub const ERR: u8 = 0x08;

const INTEREST: u8 = READ | WRITE;
const UNASKED: u8 = HUP | ERR;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Watch<K> {
    pub(super) key: K,
    pub(super) token: u64,
    pub(super) waiter: u32,
    pub(super) interest: u8,
    pub(super) armed: u8,
    pub(super) pending: u8,
    pub(super) inflight: u8,
    /// The level `observe_level` read last (WATCH at first).
    pub(super) last: u8,
    pub(super) hup_told: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Waiter {
    pub(super) tid: u32,
    pub(super) outstanding: Option<u64>,
}

/// Why a WATCH was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Interest with no read or write bit, or bits outside them.
    BadInterest,
    /// No room: every watch or waiter slot is taken.
    Full,
}

/// What an ARM did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Armed {
    /// It named the doorbell outstanding: that doorbell arrived.
    Acked,
    /// It named no doorbell outstanding (a lost one, a stale one, or none
    /// at all): whatever was in flight is pending again, to be handed over
    /// in the reply of this ARM.
    Resent,
    /// The thread waits on nothing here.
    Unknown,
}

/// One ready socket, as a doorbell or an ARM reply carries it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ready {
    pub token: u64,
    pub bits: u8,
}

/// At most `CAP` watches, each on a `K` (a socket, a connection, a port),
/// and as many waiters, one per watch at worst. The service sizes `CAP` to
/// the objects it can hold, so a watch is never refused for room while the
/// object it names exists.
pub struct Watches<K, const CAP: usize> {
    pub(super) watches: [Option<Watch<K>>; CAP],
    pub(super) waiters: [Option<Waiter>; CAP],
    /// One counter for every doorbell, so no number is ever handed out
    /// twice, even to a waiter that went and came back.
    next_seq: u64,
}

impl<K: Copy + Eq, const CAP: usize> Watches<K, CAP> {
    pub const fn new() -> Self {
        Self { watches: [None; CAP], waiters: [None; CAP], next_seq: 1 }
    }

    pub(super) fn find(&self, key: K) -> Option<usize> {
        self.watches.iter().position(|w| w.is_some_and(|w| w.key == key))
    }

    pub(super) fn waiter(&mut self, tid: u32) -> Option<&mut Waiter> {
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
    pub(super) fn drop_idle_waiters(&mut self) {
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

impl<K: Copy + Eq, const CAP: usize> Default for Watches<K, CAP> {
    fn default() -> Self {
        Self::new()
    }
}
