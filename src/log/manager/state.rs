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

//! `LogManager`: stamps each entry with TSC and CPU, chains a SHA3-256 hash
//! over messages, sends warnings and worse to its backends and every entry
//! to the RAM buffer; also its wipe. Holds `LOGGER` and `PANIC_MODE`.

use crate::arch::cpu::get_cpu_id as cpu_id;
use crate::arch::read_time_counter as tsc_now;
use crate::crypto::sha3;
use crate::log::backend::{LogBackend, RamBufferBackend};
use crate::log::types::{LogEntry, Severity};
use crate::sys::sync::IrqMutex;
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicBool, Ordering};

pub static LOGGER: IrqMutex<Option<LogManager>> = IrqMutex::new(Some(LogManager::new()));
pub static PANIC_MODE: AtomicBool = AtomicBool::new(false);

pub struct LogManager {
    backends: heapless::Vec<Box<dyn LogBackend>, 4>,
    ram_buffer: RamBufferBackend,
    last_hash: [u8; 32],
}

impl LogManager {
    pub const fn new() -> Self {
        Self {
            backends: heapless::Vec::new(),
            ram_buffer: RamBufferBackend::new(),
            last_hash: [0u8; 32],
        }
    }

    /// Overwrite the RAM log and the last link of the hash chain.
    pub fn wipe(&mut self) {
        self.ram_buffer.wipe();
        for b in self.last_hash.iter_mut() {
            /* SAFETY: b is an exclusive reference into self.last_hash. */
            unsafe { core::ptr::write_volatile(b, 0) };
        }
    }

    pub fn add_backend(&mut self, backend: Box<dyn LogBackend>) {
        let _ = self.backends.push(backend);
    }

    pub fn log(&mut self, sev: Severity, msg: &str) {
        let ts = tsc_now();
        let cpu = cpu_id();
        let mut entry =
            LogEntry { ts, cpu: cpu as u32, sev, msg: heapless::String::new(), hash: [0u8; 32] };
        let _ = entry.msg.push_str(msg);

        let mut hasher = sha3::Sha3_256::new();
        hasher.update(&self.last_hash);
        hasher.update(entry.msg.as_bytes());
        entry.hash.copy_from_slice(&hasher.finalize());
        self.last_hash = entry.hash;

        // The on-screen sinks (framebuffer/VGA console) carry only warnings and
        // worse, so a working desktop stays clean instead of scrolling boot and
        // subsystem debug chatter. The full stream, every severity, is still
        // recorded in the RAM buffer below for the in-system log viewer, so
        // nothing is lost. Lower this threshold to bring the trace back on screen.
        if (sev as u8) >= (Severity::Warn as u8) {
            for backend in self.backends.iter_mut() {
                backend.write(&entry);
            }
        }

        self.ram_buffer.write(&entry);
    }

    pub fn enter_panic_mode(&self) {
        PANIC_MODE.store(true, Ordering::SeqCst);
    }

    pub fn get_entries(&self) -> Vec<LogEntry> {
        self.ram_buffer.get_entries()
    }

    pub fn get_recent(&self, count: usize) -> Vec<LogEntry> {
        self.ram_buffer.get_recent(count)
    }

    pub fn entry_count(&self) -> usize {
        self.ram_buffer.entry_count()
    }

    pub fn clear_buffer(&mut self) {
        self.ram_buffer.clear();
    }
}
