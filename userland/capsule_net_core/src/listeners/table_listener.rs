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

//! `Listener`: one listening socket, the port and owner it was opened for,
//! and the backlog of connections it has taken that no ACCEPT has handed
//! out yet.

use alloc::vec::Vec;

#[derive(Clone, Copy)]
pub struct Listener<H, const B: usize> {
    pub owner: u32,
    pub port: u16,
    pub socket: H,
    queue: [Option<H>; B],
}

impl<H: Copy + PartialEq, const B: usize> Listener<H, B> {
    /// A listener on `port` for `owner`, its backlog empty.
    pub(super) fn new(owner: u32, port: u16, socket: H) -> Self {
        Self { owner, port, socket, queue: [None; B] }
    }

    /// Queue a connection the listening socket took. `false` when the
    /// backlog is full; the caller leaves the connection where it is.
    pub fn push(&mut self, h: H) -> bool {
        match self.queue.iter_mut().find(|s| s.is_none()) {
            Some(slot) => {
                *slot = Some(h);
                true
            }
            None => false,
        }
    }

    pub fn has_room(&self) -> bool {
        self.queue.iter().any(|s| s.is_none())
    }

    /// The oldest queued connection `ready` says is open, taken out. Older
    /// ones still in their handshake keep their place.
    pub fn take(&mut self, ready: impl Fn(H) -> bool) -> Option<H> {
        let at = self.queue.iter().position(|s| s.is_some_and(&ready))?;
        let h = self.queue[at].take();
        self.queue[at..].rotate_left(1);
        h
    }

    /// Whether an ACCEPT now would hand out a connection.
    pub fn any_ready(&self, ready: impl Fn(H) -> bool) -> bool {
        self.queue.iter().flatten().any(|h| ready(*h))
    }

    /// Put back at the front a connection `take` gave out that could not be
    /// handed on. `false` if the backlog filled in between.
    pub fn restore(&mut self, h: H) -> bool {
        if !self.has_room() {
            return false;
        }
        self.queue.rotate_right(1);
        self.queue[0] = Some(h);
        true
    }

    /// Take out every queued connection `keep` refuses.
    pub fn drop_queued(&mut self, keep: impl Fn(H) -> bool) -> Vec<H> {
        let mut gone = Vec::new();
        let mut kept = [None; B];
        let mut n = 0;
        for h in self.queue.iter().flatten() {
            if keep(*h) {
                kept[n] = Some(*h);
                n += 1;
            } else {
                gone.push(*h);
            }
        }
        self.queue = kept;
        gone
    }

    /// The listening socket and every queued connection.
    pub fn all_sockets(&self) -> Vec<H> {
        let mut all = Vec::with_capacity(B + 1);
        all.push(self.socket);
        all.extend(self.queue.iter().flatten());
        all
    }
}
