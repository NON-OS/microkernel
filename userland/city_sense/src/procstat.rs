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
//! The process table as `MkProcStat` writes it: a header for the machine,
//! then one entry per live process, both `repr(C)` in the machine
//! byte order (userland/libc/src/procstat_header.rs, procstat.rs). Read
//! here by offset, so this crate needs no libc; tests/layout.rs holds the
//! offsets to the structures.

use alloc::string::String;
use alloc::vec::Vec;

pub const HEADER_LEN: usize = 184;
pub const ENTRY_LEN: usize = 136;
/// The header version whose prefix this reader knows.
pub const VERSION: u32 = 4;
/// Entry states the kernel names zombie and terminated: gone, whatever the
/// table still says.
pub const STATE_ZOMBIE: u8 = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proc {
    pub pid: u32,
    pub state: u8,
    pub caps: u64,
    pub mem_kb: u64,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Snapshot {
    pub total_ticks: u64,
    /// Ticks spent in a program or in the kernel for one, over every CPU.
    pub busy_ticks: u64,
    pub cpus: u32,
    pub mem_total_kb: u64,
    pub mem_free_kb: u64,
    pub procs: Vec<Proc>,
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    let mut w = [0u8; 4];
    w.copy_from_slice(&b[at..at + 4]);
    u32::from_ne_bytes(w)
}

fn u64_at(b: &[u8], at: usize) -> u64 {
    let mut w = [0u8; 8];
    w.copy_from_slice(&b[at..at + 8]);
    u64::from_ne_bytes(w)
}

/// The snapshot in `bytes`, or None when they hold no whole header of a
/// version this reader knows. Entries past the bytes are not read.
pub fn parse(bytes: &[u8]) -> Option<Snapshot> {
    let head = bytes.get(..HEADER_LEN)?;
    if u32_at(head, 12) < VERSION {
        return None;
    }
    let count = u32_at(head, 8) as usize;
    let mut snap = Snapshot {
        total_ticks: u64_at(head, 0),
        busy_ticks: u64_at(head, 136).saturating_add(u64_at(head, 144)),
        cpus: u32_at(head, 128),
        mem_total_kb: u64_at(head, 16),
        mem_free_kb: u64_at(head, 56),
        procs: Vec::new(),
    };
    for e in bytes[HEADER_LEN..].chunks_exact(ENTRY_LEN).take(count) {
        let len = (e[5] as usize).min(24);
        // A name that is not UTF-8 shows its bad bytes marked, not hidden.
        let name = String::from_utf8_lossy(&e[40..40 + len]);
        snap.procs.push(Proc {
            pid: u32_at(e, 0),
            state: e[4],
            caps: u64_at(e, 16),
            mem_kb: u64_at(e, 24),
            name: name.into_owned(),
        });
    }
    Some(snap)
}

/// The live pids of the table, sorted, read with no names or counts: what the
/// City compares between two reads to learn that a process has started or
/// ended without a whole look. None for a table this reader does not know.
pub fn presence(bytes: &[u8]) -> Option<Vec<u32>> {
    let head = bytes.get(..HEADER_LEN)?;
    if u32_at(head, 12) < VERSION {
        return None;
    }
    let rows = bytes[HEADER_LEN..].chunks_exact(ENTRY_LEN).take(u32_at(head, 8) as usize);
    let mut live: Vec<u32> = rows.filter(|e| e[4] < STATE_ZOMBIE).map(|e| u32_at(e, 0)).collect();
    live.sort_unstable();
    Some(live)
}
