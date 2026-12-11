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

//! String port I/O: `insb`, `insw`, `insl`, `outsb`, `outsw` and `outsl`
//! move a buffer through one port and count the bytes.

use super::stats::PORT_STATS;
use super::types::PortValue;
use core::sync::atomic::Ordering;

/// # Safety
/// `port` is one the caller may drive: the access has no effect on memory, or on a device
/// another driver owns, that the kernel relies on.
#[inline]
pub unsafe fn insb(port: u16, buffer: &mut [u8]) {
    PORT_STATS.string_read_ops.fetch_add(1, Ordering::Relaxed);
    PORT_STATS.bytes_read.fetch_add(buffer.len() as u64, Ordering::Relaxed);
    // SAFETY: the port and what the access does to its device are for the caller to answer for
    // (the contract of this function).
    unsafe { u8::read_string_from_port(port, buffer) };
}

/// # Safety
/// `port` is one the caller may drive: the access has no effect on memory, or on a device
/// another driver owns, that the kernel relies on.
#[inline]
pub unsafe fn insw(port: u16, buffer: &mut [u16]) {
    PORT_STATS.string_read_ops.fetch_add(1, Ordering::Relaxed);
    PORT_STATS.bytes_read.fetch_add((buffer.len() * 2) as u64, Ordering::Relaxed);
    // SAFETY: the port and what the access does to its device are for the caller to answer for
    // (the contract of this function).
    unsafe { u16::read_string_from_port(port, buffer) };
}

/// # Safety
/// `port` is one the caller may drive: the access has no effect on memory, or on a device
/// another driver owns, that the kernel relies on.
#[inline]
pub unsafe fn insl(port: u16, buffer: &mut [u32]) {
    PORT_STATS.string_read_ops.fetch_add(1, Ordering::Relaxed);
    PORT_STATS.bytes_read.fetch_add((buffer.len() * 4) as u64, Ordering::Relaxed);
    // SAFETY: the port and what the access does to its device are for the caller to answer for
    // (the contract of this function).
    unsafe { u32::read_string_from_port(port, buffer) };
}

/// # Safety
/// `port` is one the caller may drive: the access has no effect on memory, or on a device
/// another driver owns, that the kernel relies on.
#[inline]
pub unsafe fn outsb(port: u16, buffer: &[u8]) {
    PORT_STATS.string_write_ops.fetch_add(1, Ordering::Relaxed);
    PORT_STATS.bytes_written.fetch_add(buffer.len() as u64, Ordering::Relaxed);
    // SAFETY: the port and what the access does to its device are for the caller to answer for
    // (the contract of this function).
    unsafe { u8::write_string_to_port(port, buffer) };
}

/// # Safety
/// `port` is one the caller may drive: the access has no effect on memory, or on a device
/// another driver owns, that the kernel relies on.
#[inline]
pub unsafe fn outsw(port: u16, buffer: &[u16]) {
    PORT_STATS.string_write_ops.fetch_add(1, Ordering::Relaxed);
    PORT_STATS.bytes_written.fetch_add((buffer.len() * 2) as u64, Ordering::Relaxed);
    // SAFETY: the port and what the access does to its device are for the caller to answer for
    // (the contract of this function).
    unsafe { u16::write_string_to_port(port, buffer) };
}

/// # Safety
/// `port` is one the caller may drive: the access has no effect on memory, or on a device
/// another driver owns, that the kernel relies on.
#[inline]
pub unsafe fn outsl(port: u16, buffer: &[u32]) {
    PORT_STATS.string_write_ops.fetch_add(1, Ordering::Relaxed);
    PORT_STATS.bytes_written.fetch_add((buffer.len() * 4) as u64, Ordering::Relaxed);
    // SAFETY: the port and what the access does to its device are for the caller to answer for
    // (the contract of this function).
    unsafe { u32::write_string_to_port(port, buffer) };
}
