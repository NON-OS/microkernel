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

//! A socket by its handle: opened, used and closed by its own holder.

use nonos_raw_packet::rate::Bucket;

use super::{handle, Client, Clients, BURST, PER_SEC};

impl Clients {
    /// Open a socket for `pid`; its handle, or None when every one is taken.
    pub fn open(
        &mut self,
        pid: u32,
        inject: bool,
        capture: bool,
        cursor: u64,
        now: u64,
    ) -> Option<u32> {
        let slot = self.slots.iter().position(Option::is_none)?;
        self.generation = (self.generation % 0x00FF_FFFF) + 1;
        self.opened[slot] = self.generation;
        let bucket = Bucket::new(BURST, PER_SEC, now);
        self.slots[slot] = Some(Client { pid, inject, capture, cursor, last_ms: now, bucket });
        Some(handle(slot, self.generation))
    }

    fn slot(&self, h: u32, pid: u32) -> Option<usize> {
        let slot = (h & 0xFF) as usize;
        let c = self.slots.get(slot)?.as_ref()?;
        (c.pid == pid && handle(slot, self.opened[slot]) == h).then_some(slot)
    }

    /// The socket `h`, when `pid` holds it; using it renews its lease.
    pub fn get(&mut self, h: u32, pid: u32, now: u64) -> Option<&mut Client> {
        let slot = self.slot(h, pid)?;
        let c = self.slots[slot].as_mut()?;
        c.last_ms = now;
        Some(c)
    }

    /// Close `h` if `pid` holds it.
    pub fn close(&mut self, h: u32, pid: u32) -> bool {
        let Some(slot) = self.slot(h, pid) else { return false };
        self.slots[slot] = None;
        self.opened[slot] = 0;
        true
    }
}
