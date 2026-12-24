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

//! What the kernel holds for this window: the capability word in its process
//! table row, and its entry in the attestation registry. Read once when the
//! window opens; neither changes while a process lives.

use core::mem::{offset_of, size_of};

use nonos_libc::procstat_header::{
    BOOT_DISK_MISSING, BOOT_DMA_ALLOWLIST, BOOT_DMA_UNCONFINED, BOOT_GROUPS_SHARED,
};
use nonos_libc::{mk_getpid, slice::bytes::proc_stat_into, ProcStatEntry, ProcStatHeader};

use super::admission::{self, Admission};
use super::dma_words::{boot_warning, no_disk, reach};
use super::proofs::admissions;
use super::proofs::judge::facts::Dma;
use super::verify::each;

/// The capability word the kernel recorded for this pid. `None` when the
/// process table did not answer or does not list this window.
pub fn held_mask() -> Option<u64> {
    let me = mk_getpid();
    if me == 0 {
        return None;
    }
    let mut held = None;
    let answered = each(|e| {
        if e.pid == me {
            held = Some(e.caps);
        }
    });
    if answered {
        held
    } else {
        None
    }
}

pub fn admission() -> Admission {
    admission::of(mk_getpid(), admissions().as_deref())
}

/// The DMA warning the kernel boot flags substantiate.
pub fn dma_warning() -> Option<&'static [u8]> {
    let flags = boot_flags()?;
    boot_warning(flags & BOOT_DMA_UNCONFINED != 0, flags & BOOT_DMA_ALLOWLIST != 0)
}

/// The disk the kernel says this boot goes without.
pub fn disk_warning() -> Option<&'static [u8]> {
    no_disk(boot_flags()? & BOOT_DISK_MISSING != 0)
}

/// What the boot flags say about the reach of devices; `None` when the
/// kernel did not answer, which is never the same as no warning.
pub fn dma() -> Option<Dma> {
    let has = |flags, bits| flags & bits != 0;
    boot_flags().map(|f| {
        reach(has(f, BOOT_DMA_UNCONFINED | BOOT_DMA_ALLOWLIST), has(f, BOOT_GROUPS_SHARED))
    })
}

fn boot_flags() -> Option<u32> {
    const FLAGS: usize = offset_of!(ProcStatHeader, boot_flags);
    let mut buf = [0; size_of::<ProcStatHeader>() + size_of::<ProcStatEntry>()];
    if proc_stat_into(&mut buf) != 1 {
        return None;
    }
    let [a, b, c, d] = [buf[FLAGS], buf[FLAGS + 1], buf[FLAGS + 2], buf[FLAGS + 3]];
    Some(u32::from_ne_bytes([a, b, c, d]))
}
