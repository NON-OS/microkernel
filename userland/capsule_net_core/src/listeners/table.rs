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

//! Passive opens, pure: which client listens on which port, the socket
//! waiting for the next SYN there, and the connections it has taken that no
//! ACCEPT has yet handed out. Listener handles sit above every connection
//! handle, so CLOSE tells the two apart by the number alone.

use alloc::vec::Vec;

/// One listening socket and the connections it has taken, not yet handed out.
#[path = "table_listener.rs"]
mod listener;
pub use listener::Listener;

/// Listener handles are `LISTENER_BASE + slot + 1`; connection handles are
/// small and 1-based, so the two ranges never meet.
pub const LISTENER_BASE: u32 = 0x4000_0000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refusal {
    PortInUse,
    Full,
}

pub struct Listeners<H, const N: usize, const B: usize> {
    slots: [Option<Listener<H, B>>; N],
}

impl<H: Copy + PartialEq, const N: usize, const B: usize> Listeners<H, N, B> {
    pub const fn new() -> Self {
        Self { slots: [None; N] }
    }

    fn slot_of(handle: u32) -> Option<usize> {
        let at = handle.checked_sub(LISTENER_BASE)?.checked_sub(1)? as usize;
        (at < N).then_some(at)
    }

    pub fn is_listener(handle: u32) -> bool {
        Self::slot_of(handle).is_some()
    }

    /// One listener on a port, whoever holds it.
    pub fn open(&mut self, owner: u32, port: u16, socket: H) -> Result<u32, Refusal> {
        if self.slots.iter().flatten().any(|l| l.port == port) {
            return Err(Refusal::PortInUse);
        }
        let at = self.slots.iter().position(|s| s.is_none()).ok_or(Refusal::Full)?;
        self.slots[at] = Some(Listener::new(owner, port, socket));
        Ok(LISTENER_BASE + at as u32 + 1)
    }

    pub fn get_mut(&mut self, handle: u32, owner: u32) -> Option<&mut Listener<H, B>> {
        self.slots.get_mut(Self::slot_of(handle)?)?.as_mut().filter(|l| l.owner == owner)
    }

    /// Close a listener its owner holds: its socket and its queue, to let go.
    pub fn close(&mut self, handle: u32, owner: u32) -> Option<Vec<H>> {
        let slot = self.slots.get_mut(Self::slot_of(handle)?)?;
        if !slot.is_some_and(|l| l.owner == owner) {
            return None;
        }
        slot.take().map(|l| l.all_sockets())
    }

    pub fn for_each_mut(&mut self, mut f: impl FnMut(&mut Listener<H, B>)) {
        for l in self.slots.iter_mut().flatten() {
            f(l);
        }
    }

    pub fn any(&self) -> bool {
        self.slots.iter().any(|s| s.is_some())
    }

    /// Take out every listener whose owner `alive` says has ended.
    pub fn take_ended(&mut self, alive: impl Fn(u32) -> bool) -> Vec<H> {
        let mut gone = Vec::new();
        for slot in self.slots.iter_mut() {
            if slot.is_some_and(|l| !alive(l.owner)) {
                gone.extend(slot.take().map(|l| l.all_sockets()).unwrap_or_default());
            }
        }
        gone
    }

    /// Take out every listener, for a route that is no longer Direct.
    pub fn take_all(&mut self) -> Vec<H> {
        self.take_ended(|_| false)
    }

    /// Forget every listener without touching the stack, as for a rebuilt one.
    pub fn forget_all(&mut self) {
        self.slots = [None; N];
    }
}
