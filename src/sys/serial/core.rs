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

//!
//! 8250/16550 UART driver for COM1 debug output.
//!
//! Standard PC serial port at 0x3F8, configured for 115200 baud 8N1.
//! Used for kernel debug logging during boot and runtime.
//!
//! Many modern machines (HP Elitedesk, some Dell Optiplex, etc) ship
//! without a physical serial port. The line status register reads 0xFF
//! on these systems, so a timeout bounds the transmit wait to avoid hanging
//! the boot process. Output is simply dropped if no UART is present.
//!

use ::core::sync::atomic::{AtomicBool, Ordering};
use spin::{Mutex, MutexGuard};

use super::lock_phase::lock_usable;

pub const SERIAL_PORT: u16 = 0x3F8;

static SERIAL_LOCK: Mutex<()> = Mutex::new(());

/*
Run one logical output unit holding the COM1 lock with interrupts
disabled, so concurrent CPUs and same-core ISRs cannot interleave
bytes mid-line. The closure must emit only through `write_byte`;
nesting another locked print inside would self-deadlock the
non-reentrant spinlock, so callers keep the byte loop inline.
Before translation on aarch64 only the boot CPU emits. Device memory
can refuse exclusive instructions, so neither lock is used.
*/
pub fn with_serial_lock<R>(f: impl FnOnce() -> R) -> R {
    crate::arch::run_without_interrupts(|| {
        // Once the machine is being stopped the holder may never run again,
        // so the lock is waited for briefly and the bytes go out either way.
        let _guard = if crate::smp::stop_begun() {
            brief_lock()
        } else {
            lock_usable().then(|| SERIAL_LOCK.lock())
        };
        f()
    })
}

/// Set while the lock has been waited for in vain (fatal.rs).
static LOST: AtomicBool = AtomicBool::new(false);

fn brief_lock() -> Option<MutexGuard<'static, ()>> {
    let tries = if lock_usable() { super::fatal::TRIES } else { 0 };
    super::fatal::brief(tries, &LOST, || SERIAL_LOCK.try_lock())
}

/*
Write single byte to serial port. Times out after ~10000 iterations
if the transmit buffer never becomes ready - prevents infinite hang
on machines without serial hardware.
*/
pub fn write_byte(ch: u8) {
    super::tail::keep(ch);
    if !QUIET.load(Ordering::Relaxed) {
        write_byte_unkept(ch);
    }
}

/// Kernel setup turned the serial log off: lines go to the tail alone, until
/// the kernel stops on an error.
static QUIET: AtomicBool = AtomicBool::new(false);

pub(crate) fn quiet() {
    QUIET.store(true, Ordering::Relaxed);
}

/// The kernel is stopping: what it says reaches the port whatever was chosen.
pub(crate) fn speak() {
    QUIET.store(false, Ordering::Relaxed);
}

/*
The same byte to the console alone, not into the tail MkLogTail hands back
(tail.rs): for a secret meant for the person at the machine and no capsule,
such as the confirmation code of a developer root (print::line_unkept).
*/
pub(super) fn write_byte_unkept(ch: u8) {
    super::column::note(ch);
    crate::arch::console::write_byte(ch);
}

/*
A line from a path that may not wait on the lock at all, an NMI landing on
the CPU that holds it: one try, and the line is dropped if the lock is held.
Interrupts are masked for the write, as `with_serial_lock` does, so a
same-core ISR cannot find the lock held and spin on it. True when written.
*/
pub fn try_write_line(bytes: &[u8]) -> bool {
    crate::arch::run_without_interrupts(|| {
        let _guard = if lock_usable() {
            let Some(guard) = SERIAL_LOCK.try_lock() else {
                return false;
            };
            Some(guard)
        } else {
            None
        };
        let parts = [super::column::opening(), bytes, b"\r\n"];
        parts.iter().flat_map(|p| p.iter()).for_each(|&ch| write_byte(ch));
        true
    })
}

pub fn is_available() -> bool {
    crate::arch::console::is_available()
}

/*
The line of the fatal path (fatal.rs): the lock if it frees in a bounded time,
written either way. On aarch64 with the MMU off the lock is not touched at
all: its word is Device memory then, and exclusive access to Device memory
is not guaranteed to work.
*/
pub fn write_fatal_line(bytes: &[u8]) {
    speak();
    let tries = if lock_usable() { super::fatal::TRIES } else { 0 };
    let parts = [super::column::opening(), bytes];
    let lock = || SERIAL_LOCK.try_lock();
    super::fatal::write_bounded(tries, &LOST, lock, write_byte, &parts);
    crate::sys::boot_log::fatal_line(bytes);
}

/*
The same fatal line to the console alone, not into the tail MkLogTail hands
back: for a trap from user mode, whose line names the addresses of the
program that faulted and the kernel's frames under them, for the person at
the machine and no capsule.
*/
pub fn write_fatal_line_unkept(bytes: &[u8]) {
    speak();
    let tries = if lock_usable() { super::fatal::TRIES } else { 0 };
    let parts = [super::column::opening(), bytes];
    let lock = || SERIAL_LOCK.try_lock();
    super::fatal::write_bounded(tries, &LOST, lock, write_byte_unkept, &parts);
    crate::sys::boot_log::fatal_line(bytes);
}
