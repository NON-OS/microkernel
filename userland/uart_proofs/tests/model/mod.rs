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

//! A PC 16550 at 0x3F8 as `console.rs` sees it through `inb` and `outb`:
//! absent (the bus reads 0xFF), or present with a transmitter that empties
//! or never does and a receiver that is flooded or idle. Every access is
//! recorded, per test thread.

use std::cell::RefCell;

pub const PORT: u16 = 0x3F8;
pub const IER: u16 = PORT + 1;
pub const LSR: u16 = PORT + 5;
pub const SCRATCH: u16 = PORT + 7;

#[derive(Default)]
pub struct Uart {
    pub present: bool,
    pub thr_empty: bool,
    pub rx_flood: bool,
    scratch: u8,
    pub reads: Vec<u16>,
    pub writes: Vec<(u16, u8)>,
}

thread_local! {
    pub static UART: RefCell<Uart> = RefCell::new(Uart::default());
}

pub fn set(present: bool, thr_empty: bool, rx_flood: bool) {
    UART.with(|u| *u.borrow_mut() = Uart { present, thr_empty, rx_flood, ..Uart::default() });
}

pub fn clear_log() {
    UART.with(|u| {
        let mut u = u.borrow_mut();
        u.reads.clear();
        u.writes.clear();
    });
}

pub fn with<R>(f: impl FnOnce(&mut Uart) -> R) -> R {
    UART.with(|u| f(&mut u.borrow_mut()))
}

/// The kernel's port accessors, in place of `src/sys/io`.
pub mod io {
    use super::{with, LSR, PORT, SCRATCH};

    /// # Safety
    /// None needed: the port is a model.
    pub unsafe fn inb(port: u16) -> u8 {
        with(|u| {
            u.reads.push(port);
            if !u.present {
                return 0xFF;
            }
            match port {
                SCRATCH => u.scratch,
                LSR => (if u.thr_empty { 0x60 } else { 0 }) | u8::from(u.rx_flood),
                PORT => 0x55,
                _ => 0,
            }
        })
    }

    /// # Safety
    /// None needed: the port is a model.
    pub unsafe fn outb(port: u16, value: u8) {
        with(|u| {
            u.writes.push((port, value));
            if u.present && port == SCRATCH {
                u.scratch = value;
            }
        })
    }
}
