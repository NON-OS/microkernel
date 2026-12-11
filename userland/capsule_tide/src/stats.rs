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
//! The engine event-log records leave the capsule as one line each on
//! the kernel log, `[TIDE] nevl <kind> <source> <body as hex>`, which the
//! the producer of event log reads through MkLogTail as it reads the box
//! report line, and frames and chains as the records of the log.

use nonos_libc::mk_debug;

/// The bodies of the engine are at most a few kilobytes (the name of the model is
/// cut to the log text limit), well inside a log line.
pub fn line(kind: u16, source: u16, body: &[u8]) {
    note(&crate::text::stats_line(kind, source, body));
}

/// A fixed line on the kernel log. A log write that fails has nowhere
/// else to go, so its result is not looked at.
pub fn note(line: &[u8]) {
    let _ = mk_debug(line.as_ptr(), line.len());
}

/// A line built in a fixed buffer, with no allocation, for before the heap
/// exists; what does not fit the buffer is cut.
pub fn say(args: core::fmt::Arguments) {
    struct Line {
        bytes: [u8; 192],
        len: usize,
    }
    impl core::fmt::Write for Line {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            let take = s.len().min(self.bytes.len() - self.len);
            self.bytes[self.len..self.len + take].copy_from_slice(&s.as_bytes()[..take]);
            self.len += take;
            Ok(())
        }
    }
    let mut l = Line { bytes: [0; 192], len: 0 };
    // Line never fails a write; a line cut short is still said.
    let _ = core::fmt::write(&mut l, args);
    note(&l.bytes[..l.len]);
}

/// A wave the drive failed, on the kernel log: the sessions it carried
/// stay where they were and the next wave tries again.
pub fn fault(e: tide_engine::tide::IoError) {
    let l: &[u8] = match e {
        tide_engine::tide::IoError::Device => b"[TIDE] wave: the volume failed a read\n",
        tide_engine::tide::IoError::Range => b"[TIDE] wave: a read past a model's file\n",
        tide_engine::tide::IoError::Memory => {
            b"[TIDE] wave: no room in the heap for a read of the model; the wave is refused\n"
        }
    };
    note(l);
}

/// How many worker threads the engine has beside its own, once, at start.
pub fn workers(n: u32) {
    note(&crate::text::workers_line(n));
}
