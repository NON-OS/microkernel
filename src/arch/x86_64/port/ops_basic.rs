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

//! Counted port I/O: `inb`, `inw`, `inl`, `outb`, `outw`, `outl`, and
//! `io_delay` through port 0x80, each updating `PORT_STATS`.

use super::stats::PORT_STATS;
use super::types::PortValue;
use core::sync::atomic::Ordering;

/// # Safety
/// Ring 0. Port 0x80 is the POST diagnostic port, which no driver owns.
#[inline]
pub unsafe fn io_delay() {
    PORT_STATS.io_delays.fetch_add(1, Ordering::Relaxed);
    // SAFETY: OUT to port 0x80 touches no memory and drives no device a
    // driver owns (the contract of this function).
    unsafe {
        core::arch::asm!("out 0x80, al", in("al") 0u8, options(nomem, nostack, preserves_flags))
    };
}

/// # Safety
/// Ring 0. Port 0x80 is the POST diagnostic port, which no driver owns.
#[inline]
pub unsafe fn io_delay_n(count: u32) {
    for _ in 0..count {
        // SAFETY: ring 0 and port 0x80 (the contract of this function).
        unsafe { io_delay() };
    }
}

/// # Safety
/// `port` is one the caller may drive: the access has no effect on memory, or on a device
/// another driver owns, that the kernel relies on.
#[inline]
pub unsafe fn inb(port: u16) -> u8 {
    PORT_STATS.read_ops.fetch_add(1, Ordering::Relaxed);
    PORT_STATS.bytes_read.fetch_add(1, Ordering::Relaxed);
    // SAFETY: the port and what the access does to its device are for the caller to answer for
    // (the contract of this function).
    unsafe { u8::read_from_port(port) }
}

/// # Safety
/// `port` is one the caller may drive: the access has no effect on memory, or on a device
/// another driver owns, that the kernel relies on.
#[inline]
pub unsafe fn inw(port: u16) -> u16 {
    PORT_STATS.read_ops.fetch_add(1, Ordering::Relaxed);
    PORT_STATS.bytes_read.fetch_add(2, Ordering::Relaxed);
    // SAFETY: the port and what the access does to its device are for the caller to answer for
    // (the contract of this function).
    unsafe { u16::read_from_port(port) }
}

/// # Safety
/// `port` is one the caller may drive: the access has no effect on memory, or on a device
/// another driver owns, that the kernel relies on.
#[inline]
pub unsafe fn inl(port: u16) -> u32 {
    PORT_STATS.read_ops.fetch_add(1, Ordering::Relaxed);
    PORT_STATS.bytes_read.fetch_add(4, Ordering::Relaxed);
    // SAFETY: the port and what the access does to its device are for the caller to answer for
    // (the contract of this function).
    unsafe { u32::read_from_port(port) }
}

/// # Safety
/// `port` is one the caller may drive: the access has no effect on memory, or on a device
/// another driver owns, that the kernel relies on.
#[inline]
pub unsafe fn outb(port: u16, value: u8) {
    PORT_STATS.write_ops.fetch_add(1, Ordering::Relaxed);
    PORT_STATS.bytes_written.fetch_add(1, Ordering::Relaxed);
    // SAFETY: the port and what the access does to its device are for the caller to answer for
    // (the contract of this function).
    unsafe { u8::write_to_port(port, value) };
}

/// # Safety
/// `port` is one the caller may drive: the access has no effect on memory, or on a device
/// another driver owns, that the kernel relies on.
#[inline]
pub unsafe fn outw(port: u16, value: u16) {
    PORT_STATS.write_ops.fetch_add(1, Ordering::Relaxed);
    PORT_STATS.bytes_written.fetch_add(2, Ordering::Relaxed);
    // SAFETY: the port and what the access does to its device are for the caller to answer for
    // (the contract of this function).
    unsafe { u16::write_to_port(port, value) };
}

/// # Safety
/// `port` is one the caller may drive: the access has no effect on memory, or on a device
/// another driver owns, that the kernel relies on.
#[inline]
pub unsafe fn outl(port: u16, value: u32) {
    PORT_STATS.write_ops.fetch_add(1, Ordering::Relaxed);
    PORT_STATS.bytes_written.fetch_add(4, Ordering::Relaxed);
    // SAFETY: the port and what the access does to its device are for the caller to answer for
    // (the contract of this function).
    unsafe { u32::write_to_port(port, value) };
}
