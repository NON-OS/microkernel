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

//! Serial print calls: `print` and `passthrough` write bytes under the
//! serial lock, and `line` and `line_unkept` write a whole line from column
//! zero, the latter kept out of the tail.

use super::core::{with_serial_lock, write_byte, write_byte_unkept};

fn emit(s: &[u8]) {
    for &ch in s {
        write_byte(ch);
    }
}

pub fn print(s: &[u8]) {
    with_serial_lock(|| emit(s));
}

/// The bytes of a process (MkDebug, stdout), in one write as it gave them; a
/// line it splits across calls is its own (column.rs keeps the kernel whole).
pub fn passthrough(s: &[u8]) {
    print(s);
}

/// A whole line, begun at column 0 (column.rs), in one write under the lock,
/// and on the screen in a bring-up build (boot_log::mirror).
pub fn line(s: &[u8]) {
    with_serial_lock(|| {
        emit(super::column::opening());
        emit(s);
        emit(b"\r\n");
    });
    crate::sys::boot_log::mirror(s);
}

/// A whole line for the console and nothing else: never kept in the tail
/// that MkLogTail reads back to capsules (tail.rs). For a secret meant for
/// the person at the machine.
pub fn line_unkept(s: &[u8]) {
    with_serial_lock(|| {
        for &ch in super::column::opening().iter().chain(s).chain(b"\r\n") {
            write_byte_unkept(ch);
        }
    });
}

pub fn println(s: &[u8]) {
    with_serial_lock(|| {
        emit(s);
        emit(b"\r\n");
    });
    // After the lock is let go: the screen draw prints nothing to serial.
    if s.starts_with(b"[FATAL]") {
        crate::sys::boot_log::fatal_line(s);
    }
    crate::sys::boot_log::mirror(s);
}
