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

//! The TCP connections net.core holds for its clients, each with the client
//! that opened it and whether a listener took it (a passive open) rather
//! than the connect of the client. Generic over the socket handle, so host
//! proofs run the same table with a handle of their own.
//!
//! A handle carries the era of the table in its top sixteen bits. Every
//! client reaches net.core through net.sockets, so the owner check alone
//! could not tell one app's connection from another's: after the table was
//! forgotten, an old handle named whatever connection took its slot next.
//! A handle of another era is refused, as one of a net.core that restarted
//! is, whose table began at an era of its own.

use alloc::vec::Vec;

/// The bits of an era: a handle is below 2^30, where listener handles begin.
const ERA_MASK: u16 = 0x3fff;

/// `N` connections, each the opener pid and the socket handle of the stack,
/// and for each slot whether its connection came in through a listener.
pub struct Handles<H, const N: usize> {
    slots: [Option<(u32, H)>; N],
    passive: [bool; N],
    /// The era handles carry now; 0 until one is begun.
    era: u16,
}

impl<H: Copy, const N: usize> Handles<H, N> {
    /// The most connections one client holds, so no one client can take
    /// every connection from the rest.
    pub const PER_OWNER: usize = N / 2;

    pub const fn new() -> Self {
        Self { slots: [None; N], passive: [false; N], era: 0 }
    }

    /// The era handles carry now; 0 until one is begun.
    pub fn era(&self) -> u16 {
        self.era
    }

    /// Forget every connection and hand out handles of `era` from now on,
    /// its low fourteen bits and never 0, so a handle stays below the
    /// listeners' (`listeners::table::LISTENER_BASE`).
    pub fn begin_era(&mut self, era: u16) {
        self.slots = [None; N];
        self.passive = [false; N];
        self.era = (era & ERA_MASK).max(1);
    }

    /// The slot `index` names, when it is of this era.
    fn slot_of(&self, index: u32) -> Option<usize> {
        let low = (index & 0xffff) as usize;
        (index >> 16 == u32::from(self.era) && low != 0 && low <= N).then(|| low - 1)
    }

    // Handles are 1-based: 0 is reserved as the null handle so a caller can use zero
    // as a sentinel (net.sockets stores a transport handle and treats 0 as "not
    // connected"). The external handle is the era above `slot index + 1`;
    // get/free undo both.
    pub fn alloc(&mut self, owner_pid: u32, handle: H) -> Option<u32> {
        self.alloc_as(owner_pid, handle, false)
    }

    /// A connection a listener took, handed to its owner by an ACCEPT.
    pub fn alloc_passive(&mut self, owner_pid: u32, handle: H) -> Option<u32> {
        self.alloc_as(owner_pid, handle, true)
    }

    fn alloc_as(&mut self, owner_pid: u32, handle: H, passive: bool) -> Option<u32> {
        if self.held_by(owner_pid) >= Self::PER_OWNER {
            return None;
        }
        let at = self.slots.iter().position(|s| s.is_none())?;
        self.slots[at] = Some((owner_pid, handle));
        self.passive[at] = passive;
        Some(u32::from(self.era) << 16 | (at as u32 + 1))
    }

    /// Every connection held: its owner, its handle, whether a listener took it.
    pub fn each(&self) -> impl Iterator<Item = (u32, H, bool)> + '_ {
        self.slots.iter().zip(self.passive.iter()).filter_map(|(s, p)| s.map(|(o, h)| (o, h, *p)))
    }

    /// Whether `index` is a connection a listener took, held by `sender_pid`.
    pub fn is_passive(&self, index: u32, sender_pid: u32) -> bool {
        self.get(index, sender_pid).is_some()
            && self.slot_of(index).is_some_and(|at| self.passive[at])
    }

    pub fn get(&self, index: u32, sender_pid: u32) -> Option<H> {
        let at = self.slot_of(index)?;
        self.slots[at].and_then(|(owner, h)| if owner == sender_pid { Some(h) } else { None })
    }

    pub fn free(&mut self, index: u32, sender_pid: u32) {
        let Some(at) = self.slot_of(index) else {
            return;
        };
        if matches!(self.slots[at], Some((owner, _)) if owner == sender_pid) {
            self.slots[at] = None;
            self.passive[at] = false;
        }
    }

    /// How many connections `owner_pid` holds.
    pub fn held_by(&self, owner_pid: u32) -> usize {
        self.slots.iter().flatten().filter(|(owner, _)| *owner == owner_pid).count()
    }

    /// Take out every connection whose client `alive` says has ended, for
    /// the caller to let go of as the close of that client would have. Only the
    /// client can close its connection, so one that ended without closing
    /// held its place, and the connection of its peer, for good.
    pub fn take_ended(&mut self, alive: impl Fn(u32) -> bool) -> Vec<H> {
        let mut gone = Vec::new();
        for (slot, passive) in self.slots.iter_mut().zip(self.passive.iter_mut()) {
            if let Some((owner, handle)) = *slot {
                if !alive(owner) {
                    gone.push(handle);
                    *slot = None;
                    *passive = false;
                }
            }
        }
        gone
    }

    /// Forget every connection without touching the stack. For a stack that
    /// was rebuilt: each handle here names a socket in the old socket set.
    pub fn forget_all(&mut self) {
        self.begin_era(self.era.wrapping_add(1));
    }
}
