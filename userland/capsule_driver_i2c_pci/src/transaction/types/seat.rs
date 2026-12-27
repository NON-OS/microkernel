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

//! Each client of the bus holds a seat of its own: a client drives one
//! device, so it reaches the devices in the open reach that no other client
//! holds, until a read of a device's HID descriptor gives it that device,
//! which it then holds alone (narrow.rs). Two clients on one bus, a touchpad
//! driver and a keyboard driver, never reach each other's device, and a
//! client never reaches more than one device once it holds one.

use super::reach::Reach;

/// The clients one bus seats: a touchpad and a keyboard.
pub const MAX_SEATS: usize = 2;

#[derive(Clone, Copy, Default)]
struct Seat {
    /// The client's process, 0 when the seat is free.
    pid: u32,
    /// The device the client read the HID descriptor of.
    held: Option<(u8, u16)>,
    /// How many times it asked OP_ACPI_HID (named.rs).
    asks: usize,
}

#[derive(Clone, Copy, Default)]
pub struct Seats {
    list: [Seat; MAX_SEATS],
}

impl Seats {
    fn at(&self, pid: u32) -> Option<usize> {
        if pid == 0 {
            return None;
        }
        self.list.iter().position(|s| s.pid == pid)
    }

    /// The seat of `pid`, given to it when it has none and one is free. A
    /// seat's asks start at its place, so two clients asking at once are
    /// named different devices first.
    pub fn sit(&mut self, pid: u32) -> Option<usize> {
        if let Some(i) = self.at(pid) {
            return Some(i);
        }
        let i = self.list.iter().position(|s| s.pid == 0).filter(|_| pid != 0)?;
        self.list[i] = Seat { pid, held: None, asks: i };
        Some(i)
    }

    /// Free each seat whose client is gone (`alive` says no): a HID driver
    /// started again has a new pid, and the device its old pid held goes back
    /// to the reach. A live client's seat is never freed.
    pub fn free_gone(&mut self, alive: impl Fn(u32) -> bool) {
        for s in self.list.iter_mut().filter(|s| s.pid != 0 && !alive(s.pid)) {
            *s = Seat::default();
        }
    }

    /// Whether `pid` has a seat here.
    pub fn seated(&self, pid: u32) -> bool {
        self.at(pid).is_some()
    }

    /// How many clients sit here.
    pub fn clients(&self) -> usize {
        self.list.iter().filter(|s| s.pid != 0).count()
    }

    /// What `pid` would reach here, seated as `sit` would seat it, without
    /// seating it.
    pub fn peek(&self, pid: u32, open: Reach) -> Reach {
        let mut seats = *self;
        match seats.sit(pid) {
            Some(_) => seats.reach(pid, open),
            None => Reach::default(),
        }
    }

    /// What `pid` may reach: the device it holds, or else the open reach
    /// without every device another client holds. Nothing without a seat.
    pub fn reach(&self, pid: u32, open: Reach) -> Reach {
        let Some(i) = self.at(pid) else { return Reach::default() };
        if let Some(d) = self.list[i].held {
            return Reach::declared([d]);
        }
        let others = self.list.iter().enumerate().filter(|&(j, _)| j != i);
        open.without(&Reach::declared(others.filter_map(|(_, s)| s.held)))
    }

    /// After a read by `pid`: when it was a device's HID descriptor, the
    /// client holds that device from now on.
    pub fn after_read(&mut self, pid: u32, open: Reach, addr: u8, write: &[u8], read: &[u8]) {
        let answered = self.reach(pid, open).answered(addr, write, read);
        if let (Some(i), Some(d)) = (self.at(pid), answered) {
            self.list[i].held = Some(d);
        }
    }

    /// The next device in `pid`'s reach, for OP_ACPI_HID.
    pub fn named(&mut self, pid: u32, open: Reach) -> Option<(u8, u16)> {
        let i = self.at(pid)?;
        let asks = core::cell::Cell::new(self.list[i].asks);
        let named = self.reach(pid, open).named(&asks);
        self.list[i].asks = asks.get();
        named
    }

    /// `pid` lets go of the device it held, as it refuses it.
    pub fn let_go(&mut self, pid: u32) {
        if let Some(i) = self.at(pid) {
            self.list[i].held = None;
        }
    }
}
