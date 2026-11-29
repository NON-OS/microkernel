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
//! The second hop: what net.core tells this service about the transports
//! under its sockets, fanned out to the client threads that watch them.
//! The stack is left out (the caller passes what net.core said and how to
//! send), so sockets_proofs runs every path.
//!
//! The token this service hands net.core for a socket is its key, so what
//! net.core tells comes back naming the socket. net.core reports rises it
//! read itself; here the E_AGAIN rule arms a direction again (rearm.rs), as
//! this service sees every op its clients make.

use alloc::vec::Vec;

use super::doorbell::encode;
use super::table::{Ready, Refused, Watches};
use crate::sockets::SocketKey;

/// The token net.core is given for `key`.
pub fn token_of(key: SocketKey) -> u64 {
    (u64::from(key.pid) << 32) | u64::from(key.handle)
}

/// The socket a token from net.core names.
pub fn key_of(token: u64) -> SocketKey {
    SocketKey { pid: (token >> 32) as u32, handle: token as u32 }
}

/// What became of a doorbell sent to a waiter thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sent {
    Delivered,
    /// Its inbox is full: tried again next turn, nothing lost.
    Busy,
    /// The thread is gone: its watches go with it.
    Gone,
}

pub struct Fan<const CAP: usize> {
    watches: Watches<SocketKey, CAP>,
    /// Waiters whose doorbell found their inbox full: rung again on the
    /// next turn.
    retry: Vec<u32>,
}

impl<const CAP: usize> Fan<CAP> {
    pub const fn new() -> Self {
        Self { watches: Watches::new(), retry: Vec::new() }
    }

    /// WATCH `key` for `waiter` with `token`, at `level` (net.core's).
    pub fn watch(
        &mut self,
        key: SocketKey,
        interest: u8,
        token: u64,
        waiter: u32,
        level: u8,
    ) -> Result<u8, Refused> {
        self.watches.watch(key, interest, token, waiter, level)
    }

    /// UNWATCH, a close, or a reaped socket: nothing more is told of it.
    pub fn unwatch(&mut self, key: SocketKey) {
        self.watches.unwatch(key);
    }

    /// An op on `key` answered "nothing now" in `dir`.
    pub fn rearm(&mut self, key: SocketKey, dir: u8) {
        self.watches.rearm(key, dir);
    }

    /// net.core says the transport under the socket `token` names rose in
    /// `bits`: the waiter now due a doorbell, if any.
    pub fn told(&mut self, token: u64, bits: u8) -> Option<u32> {
        self.watches.observe(key_of(token), bits)
    }

    /// Whether a waiter is owed a retry.
    pub fn owes(&self) -> bool {
        !self.retry.is_empty()
    }

    /// Ring each waiter in `due`, and each owed a retry. `buf` holds one
    /// doorbell; `send` says whether it was delivered.
    pub fn ring(
        &mut self,
        due: &[u32],
        port: u32,
        buf: &mut [u8],
        mut send: impl FnMut(u32, &[u8]) -> Sent,
    ) {
        let mut all = core::mem::take(&mut self.retry);
        for tid in due {
            if !all.contains(tid) {
                all.push(*tid);
            }
        }
        for tid in all {
            let mut out = [Ready { token: 0, bits: 0 }; CAP];
            let Some((seq, n, more)) = self.watches.harvest(tid, CAP, &mut out) else { continue };
            let sent = match encode(port, seq, more, &out[..n], buf) {
                Some(len) => send(tid, &buf[..len]),
                None => Sent::Busy,
            };
            match sent {
                Sent::Delivered => {}
                // Back to pending, nothing outstanding, tried next turn.
                Sent::Busy => {
                    let _ = self.watches.arm(tid, 0);
                    if !self.retry.contains(&tid) {
                        self.retry.push(tid);
                    }
                }
                Sent::Gone => self.watches.forget_waiter(tid),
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

impl<const CAP: usize> Default for Fan<CAP> {
    fn default() -> Self {
        Self::new()
    }
}
