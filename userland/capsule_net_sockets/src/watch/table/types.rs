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

//! The types of the watch table: the readiness bits, one watch, one waiter,
//! what WATCH and ARM answer, and the table itself.

/// Readable: a recv would return data, or a listener has a connection.
pub const READ: u8 = 0x01;
/// Writable: a send would be taken, or a connect has completed.
pub const WRITE: u8 = 0x02;
/// The peer has finished, or the connection is gone: reported unasked.
pub const HUP: u8 = 0x04;
/// The socket failed: reported unasked.
pub const ERR: u8 = 0x08;

pub(super) const INTEREST: u8 = READ | WRITE;
pub(super) const UNASKED: u8 = HUP | ERR;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) struct Watch<K> {
    pub(in super::super) key: K,
    pub(in super::super) token: u64,
    pub(in super::super) waiter: u32,
    pub(in super::super) interest: u8,
    pub(in super::super) armed: u8,
    pub(in super::super) pending: u8,
    pub(in super::super) inflight: u8,
    /// The level `observe_level` read last (WATCH at first).
    pub(in super::super) last: u8,
    pub(in super::super) hup_told: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) struct Waiter {
    pub(in super::super) tid: u32,
    pub(in super::super) outstanding: Option<u64>,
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
    pub(in super::super) watches: [Option<Watch<K>>; CAP],
    pub(in super::super) waiters: [Option<Waiter>; CAP],
    /// One counter for every doorbell, so no number is ever handed out
    /// twice, even to a waiter that went and came back.
    pub(super) next_seq: u64,
}

impl<K: Copy + Eq, const CAP: usize> Watches<K, CAP> {
    pub const fn new() -> Self {
        Self { watches: [None; CAP], waiters: [None; CAP], next_seq: 1 }
    }
}

impl<K: Copy + Eq, const CAP: usize> Default for Watches<K, CAP> {
    fn default() -> Self {
        Self::new()
    }
}
