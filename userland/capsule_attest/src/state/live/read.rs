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
//! Filling it from the kernel.

use alloc::vec;
use alloc::vec::Vec;
use core::mem::size_of;

use nonos_libc::{mk_proc_stat, ProcStatEntry, ProcStatHeader};

use super::types::{Capsule, Snapshot, MAX_PROCS};
use super::whole::read_whole;

const HEADER_LEN: usize = size_of::<ProcStatHeader>();
const ENTRY_LEN: usize = size_of::<ProcStatEntry>();

/// Every entry of the table of the kernel, or `None` when it will not answer.
pub fn table() -> Option<Vec<ProcStatEntry>> {
    let total = || usize::try_from(mk_proc_stat(core::ptr::null_mut(), 0)).ok();
    read_whole(total, |room| {
        let asked = u32::try_from(room).ok()?;
        let mut buf = vec![0u8; HEADER_LEN.checked_add(room.checked_mul(ENTRY_LEN)?)?];
        let written = usize::try_from(mk_proc_stat(buf.as_mut_ptr(), asked)).ok()?.min(room);
        let at = |i: usize| HEADER_LEN + i * ENTRY_LEN;
        // SAFETY: eKisNonos <ekisanon@proton.me> - entry i ends at at(i + 1) <= buf.len(),
        // as i < written <= room, and an entry is plain data read unaligned.
        let entry = |i| unsafe { core::ptr::read_unaligned(buf.as_ptr().add(at(i)) as *const ProcStatEntry) };
        Some((0..written).map(entry).collect())
    })
}

/// Read the table. `None` when the kernel will not answer or the table holds
/// more than a snapshot does, which every caller must forward as "not
/// established" rather than as a verdict over part of the machine.
pub fn snapshot() -> Option<Snapshot> {
    let entries = table()?;
    if entries.len() > MAX_PROCS {
        return None;
    }
    let mut snap = Snapshot {
        capsules: [const { Capsule { name: [0; 24], name_len: 0, caps: 0 } }; MAX_PROCS],
        count: 0,
    };
    for e in &entries {
        let n = (e.name_len as usize).min(24);
        let slot = &mut snap.capsules[snap.count];
        slot.name[..n].copy_from_slice(&e.name[..n]);
        slot.name_len = n as u8;
        slot.caps = e.caps;
        snap.count += 1;
    }
    Some(snap)
}
