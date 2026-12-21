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

//! What this capsule reads of the machine through `MkProcStat`: the free
//! frames from its header, and whether a process of a name still runs,
//! which only a holder of `ProcessControl` reads unredacted.

use core::mem::{offset_of, size_of};

use nonos_libc::slice::service::mmap_fresh;
use nonos_libc::{mk_munmap, mk_proc_stat, ProcStatEntry, ProcStatHeader, PROC_NAME_LEN};

const ENTRIES: usize = 512;
const MAX_ENTRIES: u32 = 512;
const PROT_RW: u32 = 0x3;
const HEADER: usize = size_of::<ProcStatHeader>();
const ENTRY: usize = size_of::<ProcStatEntry>();
/// The table, rounded up to whole pages.
const BUF: usize = (HEADER + ENTRIES * ENTRY).next_multiple_of(4096);

fn word(buf: &[u8], at: usize) -> u64 {
    let mut b = [0u8; 8];
    if let Some(s) = buf.get(at..at + 8) {
        b.copy_from_slice(s);
    }
    u64::from_le_bytes(b)
}

/// The free frames now, or None if the kernel would not say.
pub fn free_frames() -> Option<u64> {
    let mut buf = [0u8; HEADER + ENTRY];
    (mk_proc_stat(buf.as_mut_ptr(), 1) >= 0)
        .then(|| word(&buf, offset_of!(ProcStatHeader, mem_free_kb)) / 4)
}

/// Whether a process whose name holds one of `names` runs now, or None if
/// the kernel would not say or no mapping holds its table.
pub fn any_running(names: &[&[u8]]) -> Option<bool> {
    let p = mmap_fresh(BUF, PROT_RW).ok().filter(|p| !p.is_null())?;
    // SAFETY: a fresh private mapping of BUF bytes, read and write, which
    // nothing else holds; it is unmapped below, after the last use of `buf`.
    let buf = unsafe { core::slice::from_raw_parts_mut(p, BUF) };
    let n = usize::try_from(mk_proc_stat(buf.as_mut_ptr(), MAX_ENTRIES)).ok();
    let found =
        n.map(|n| (0..n.min(ENTRIES)).filter_map(|i| entry(buf, i)).any(|e| named(e, names)));
    let _ = mk_munmap(p, BUF);
    found
}

fn entry(buf: &[u8], i: usize) -> Option<&[u8]> {
    buf.get(HEADER + i * ENTRY..HEADER + (i + 1) * ENTRY)
}

fn named(entry: &[u8], names: &[&[u8]]) -> bool {
    let len = usize::from(entry[offset_of!(ProcStatEntry, name_len)]).min(PROC_NAME_LEN);
    let at = offset_of!(ProcStatEntry, name);
    let name = &entry[at..at + len];
    names.iter().any(|w| name.windows(w.len()).any(|x| x == *w))
}
