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

//! Delayed port I/O: `inb_p`, `outb_p`, `inw_p` and `outw_p` follow each
//! access with an `io_delay`.

use super::ops_basic::{inb, inw, io_delay, outb, outw};

/// # Safety
/// `port` is one the caller may drive: the access has no effect on memory, or on a device
/// another driver owns, that the kernel relies on.
#[inline]
pub unsafe fn inb_p(port: u16) -> u8 {
    // SAFETY: the port and what the access does to its device are for the caller to answer for
    // (the contract of this function).
    let value = unsafe { inb(port) };
    // SAFETY: ring 0, and port 0x80 is owned by no driver.
    unsafe { io_delay() };
    value
}

/// # Safety
/// `port` is one the caller may drive: the access has no effect on memory, or on a device
/// another driver owns, that the kernel relies on.
#[inline]
pub unsafe fn outb_p(port: u16, value: u8) {
    // SAFETY: the port and what the access does to its device are for the caller to answer for
    // (the contract of this function).
    unsafe { outb(port, value) };
    // SAFETY: ring 0, and port 0x80 is owned by no driver.
    unsafe { io_delay() };
}

/// # Safety
/// `port` is one the caller may drive: the access has no effect on memory, or on a device
/// another driver owns, that the kernel relies on.
#[inline]
pub unsafe fn inw_p(port: u16) -> u16 {
    // SAFETY: the port and what the access does to its device are for the caller to answer for
    // (the contract of this function).
    let value = unsafe { inw(port) };
    // SAFETY: ring 0, and port 0x80 is owned by no driver.
    unsafe { io_delay() };
    value
}

/// # Safety
/// `port` is one the caller may drive: the access has no effect on memory, or on a device
/// another driver owns, that the kernel relies on.
#[inline]
pub unsafe fn outw_p(port: u16, value: u16) {
    // SAFETY: the port and what the access does to its device are for the caller to answer for
    // (the contract of this function).
    unsafe { outw(port, value) };
    // SAFETY: ring 0, and port 0x80 is owned by no driver.
    unsafe { io_delay() };
}
