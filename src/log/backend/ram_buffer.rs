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

use super::traits::LogBackend;
use crate::log::types::LogEntry;

pub const RAM_BUF_SIZE: usize = 1024;

pub struct RamBufferBackend {
    buf: [Option<LogEntry>; RAM_BUF_SIZE],
    head: usize,
}

impl RamBufferBackend {
    pub const fn new() -> Self {
        const NONE: Option<LogEntry> = None;
        Self { buf: [NONE; RAM_BUF_SIZE], head: 0 }
    }

    /// A copy of the entry at `idx`. A function of its own because the
    /// extraction cannot translate a borrow into an element of the array.
    fn at(&self, idx: usize) -> Option<LogEntry> {
        self.buf[idx].clone()
    }

    pub fn get_entries(&self) -> alloc::vec::Vec<LogEntry> {
        let mut entries = alloc::vec::Vec::with_capacity(RAM_BUF_SIZE);

        for i in 0..RAM_BUF_SIZE {
            let idx = (self.head + i) % RAM_BUF_SIZE;
            if let Some(entry) = self.at(idx) {
                entries.push(entry);
            }
        }

        entries
    }

    pub fn get_recent(&self, count: usize) -> alloc::vec::Vec<LogEntry> {
        let mut entries = alloc::vec::Vec::with_capacity(count.min(RAM_BUF_SIZE));

        let mut i = 0;
        let mut done = false;
        while i < RAM_BUF_SIZE && !done {
            let idx = (self.head + RAM_BUF_SIZE - 1 - i) % RAM_BUF_SIZE;
            if let Some(entry) = self.at(idx) {
                entries.push(entry);
                done = entries.len() >= count;
            }
            i += 1;
        }

        entries.reverse();
        entries
    }

    pub fn entry_count(&self) -> usize {
        self.buf.iter().filter(|e| e.is_some()).count()
    }

    /// Overwrite every entry bytes, message and hash included, then empty
    /// the buffer. `clear` only marks the entries empty and leaves the text in
    /// memory; this is that of the shutdown wipe, since the buffer lives in a static
    /// the heap erase never reaches.
    pub fn wipe(&mut self) {
        let p = self.buf.as_mut_ptr().cast::<u8>();
        for i in 0..core::mem::size_of_val(&self.buf) {
            /*
             * SAFETY: p points at self.buf, which is size_of_val(&self.buf)
             * bytes this &mut owns; the zeroes are overwritten with valid
             * values below before anything reads an entry.
             */
            unsafe { core::ptr::write_volatile(p.add(i), 0) };
        }
        for entry in self.buf.iter_mut() {
            /*
             * SAFETY: entry is a valid, exclusive pointer into self.buf.
             * write does not drop the zeroed old value, which LogEntry does
             * not need: it owns no allocation.
             */
            unsafe { core::ptr::write(entry, None) };
        }
        self.head = 0;
    }

    pub fn clear(&mut self) {
        for entry in &mut self.buf {
            *entry = None;
        }
        self.head = 0;
    }
}

impl LogBackend for RamBufferBackend {
    fn write(&mut self, entry: &LogEntry) {
        self.buf[self.head] = Some(LogEntry {
            ts: entry.ts,
            cpu: entry.cpu,
            sev: entry.sev,
            msg: entry.msg.clone(),
            hash: entry.hash,
        });
        self.head = (self.head + 1) % RAM_BUF_SIZE;
    }
}
