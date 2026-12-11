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

//! `Port<T>`: a typed I/O port handle whose unsafe `read`, `write` and
//! string transfers go through `PortValue` and update `PORT_STATS`.

use super::value::PortValue;
use crate::arch::x86_64::port::stats::PORT_STATS;
use core::marker::PhantomData;
use core::sync::atomic::Ordering;

#[derive(Debug, Clone, Copy)]
pub struct Port<T: PortValue> {
    port: u16,
    _marker: PhantomData<T>,
}

impl<T: PortValue> Port<T> {
    #[inline]
    pub const fn new(port: u16) -> Self {
        Self { port, _marker: PhantomData }
    }

    #[inline]
    pub const fn port(&self) -> u16 {
        self.port
    }

    /// # Safety
    /// `port` is one the caller may drive: the access has no effect on memory, or on a device
    /// another driver owns, that the kernel relies on.
    #[inline]
    pub unsafe fn read(&self) -> T {
        PORT_STATS.read_ops.fetch_add(1, Ordering::Relaxed);
        PORT_STATS.bytes_read.fetch_add(T::size() as u64, Ordering::Relaxed);
        // SAFETY: the port and what the access does to its device are for the caller to answer
        // for (the contract of this function).
        unsafe { T::read_from_port(self.port) }
    }

    /// # Safety
    /// `port` is one the caller may drive: the access has no effect on memory, or on a device
    /// another driver owns, that the kernel relies on.
    #[inline]
    pub unsafe fn write(&self, value: T) {
        PORT_STATS.write_ops.fetch_add(1, Ordering::Relaxed);
        PORT_STATS.bytes_written.fetch_add(T::size() as u64, Ordering::Relaxed);
        // SAFETY: the port and what the access does to its device are for the caller to answer
        // for (the contract of this function).
        unsafe { T::write_to_port(self.port, value) };
    }

    /// # Safety
    /// `port` is one the caller may drive: the access has no effect on memory, or on a device
    /// another driver owns, that the kernel relies on.
    #[inline]
    pub unsafe fn read_string(&self, buffer: &mut [T]) {
        PORT_STATS.string_read_ops.fetch_add(1, Ordering::Relaxed);
        PORT_STATS.bytes_read.fetch_add((buffer.len() * T::size()) as u64, Ordering::Relaxed);
        // SAFETY: the port and what the access does to its device are for the caller to answer
        // for (the contract of this function).
        unsafe { T::read_string_from_port(self.port, buffer) };
    }

    /// # Safety
    /// `port` is one the caller may drive: the access has no effect on memory, or on a device
    /// another driver owns, that the kernel relies on.
    #[inline]
    pub unsafe fn write_string(&self, buffer: &[T]) {
        PORT_STATS.string_write_ops.fetch_add(1, Ordering::Relaxed);
        PORT_STATS.bytes_written.fetch_add((buffer.len() * T::size()) as u64, Ordering::Relaxed);
        // SAFETY: the port and what the access does to its device are for the caller to answer
        // for (the contract of this function).
        unsafe { T::write_string_to_port(self.port, buffer) };
    }
}
