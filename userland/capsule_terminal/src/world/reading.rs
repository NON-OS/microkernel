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

//! What one read of the process table yields: the totals the world is
//! lit by, and the numbers behind them that the signboard shows. Fields
//! are taken at their offsets in the reply, so no unaligned read is made.

use alloc::vec::Vec;
use core::mem::offset_of;

use nonos_libc::{ProcStatEntry, PROC_NAME_LEN};
use nonos_scene::drive::Totals;

pub fn u64_at(buf: &[u8], at: usize) -> u64 {
    let b = buf.get(at..at + 8).and_then(|s| <[u8; 8]>::try_from(s).ok());
    b.map_or(0, u64::from_le_bytes)
}

/// A capsule's name and the IPC messages it has received and sent.
#[derive(Clone)]
pub struct Capsule {
    pub pid: u32,
    pub name: ([u8; PROC_NAME_LEN], usize),
    pub rx: u64,
    pub tx: u64,
    /// Scheduler ticks it has run, since it started.
    pub run: u64,
}

impl Capsule {
    /// One entry of the reply, `e` being exactly its bytes.
    pub fn parse(e: &[u8]) -> Capsule {
        let len = (e[offset_of!(ProcStatEntry, name_len)] as usize).min(PROC_NAME_LEN);
        let mut name = [0u8; PROC_NAME_LEN];
        name[..len].copy_from_slice(&e[offset_of!(ProcStatEntry, name)..][..len]);
        let at = offset_of!(ProcStatEntry, pid);
        Capsule {
            pid: e.get(at..at + 4).and_then(|s| s.try_into().ok()).map_or(0, u32::from_le_bytes),
            name: (name, len),
            rx: u64_at(e, offset_of!(ProcStatEntry, ipc_rx)),
            tx: u64_at(e, offset_of!(ProcStatEntry, ipc_tx)),
            run: u64_at(e, offset_of!(ProcStatEntry, run_ticks)),
        }
    }

    pub fn name(&self) -> &[u8] {
        &self.name.0[..self.name.1]
    }
}

#[derive(Clone, Default)]
pub struct Reading {
    pub totals: Totals,
    /// Scheduler ticks since boot.
    pub ticks: u64,
    /// Memory in all and free, in KiB.
    pub mem_kb: (u64, u64),
    /// The 1, 5 and 15 minute load averages, Q11 fixed point (2048 is 1.00).
    pub load: [u64; 3],
    pub capsules: Vec<Capsule>,
}
