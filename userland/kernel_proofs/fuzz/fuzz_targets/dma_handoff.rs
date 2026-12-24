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

//! Any bytes as a DMA hand-off record, a framebuffer and the profile, through
//! the kernel's rule (`src/boot/handoff/types/dma_rule.rs`), mounted here by
//! path with the record it reads. It never panics, and a record it accepts
//! holds what the kernel then relies on: the magic, a count inside the
//! table, only scanout and unstopped endpoints, none listed twice, nothing
//! unstopped under Hardened, no entry trusted under overflow, and a scanout
//! that is the framebuffer rounded out to pages with an owner listed.

#![no_main]

#[path = "../../../../src/boot/handoff/types/dma.rs"]
mod dma;
#[path = "../../../../src/boot/handoff/types/dma_rule.rs"]
mod dma_rule;
#[path = "../../../../src/boot/handoff/types/dma_verdict.rs"]
mod dma_verdict;

use dma::*;
use dma_rule::{check, DmaVerdict};
use libfuzzer_sys::fuzz_target;

fn u64_at(b: &[u8], at: usize) -> u64 {
    let mut w = [0u8; 8];
    w.iter_mut().zip(b.iter().skip(at)).for_each(|(d, s)| *d = *s);
    u64::from_le_bytes(w)
}

/// The record from the bytes at the places `#[repr(C)]` gives its fields.
fn record(b: &[u8]) -> DmaHandoff {
    let byte = |at: usize| b.get(at).copied().unwrap_or(0);
    let mut r = DmaHandoff {
        magic: u64_at(b, 0) as u32,
        preboot: byte(4),
        count: byte(5),
        flags: byte(6),
        reserved: byte(7),
        scanout_base: u64_at(b, 8),
        scanout_len: u64_at(b, 16),
        ..Default::default()
    };
    for (i, m) in r.masters.iter_mut().enumerate() {
        let at = 24 + i * 8;
        *m = DmaMaster {
            segment: u16::from_le_bytes([byte(at), byte(at + 1)]),
            bus: byte(at + 2),
            devfn: byte(at + 3),
            reason: byte(at + 4),
            reserved: [byte(at + 5), byte(at + 6), byte(at + 7)],
        };
    }
    r
}

fuzz_target!(|data: &[u8]| {
    let Some((&mode, rest)) = data.split_first() else { return };
    let mut r = record(rest);
    if mode & 1 != 0 {
        r.magic = DMA_HANDOFF_MAGIC;
    }
    let fb = (mode & 2 != 0).then(|| (u64_at(rest, 152), u64_at(rest, 160)));
    let hardened = mode & 4 != 0;
    let DmaVerdict::Accepted(a) = check(true, &r, fb, hardened, |_| false) else { return };
    assert_eq!(r.magic, DMA_HANDOFF_MAGIC);
    let used = &r.masters[..usize::from(r.count)];
    assert!(used.len() <= MAX_DMA_MASTERS && r.preboot <= DMA_PREBOOT_UNREADABLE);
    assert!(r.masters[used.len()..].iter().all(|m| *m == DmaMaster::default()));
    assert!(used.iter().all(|m| (DMA_REASON_SCANOUT..=DMA_REASON_BOOT_DISK).contains(&m.reason)));
    let disks = used.iter().filter(|m| m.reason == DMA_REASON_BOOT_DISK).count();
    assert!(disks <= 1, "two boot disks");
    for (i, m) in used.iter().enumerate() {
        let key = (m.segment, m.bus, m.devfn);
        assert!(used[..i].iter().all(|o| (o.segment, o.bus, o.devfn) != key), "listed twice");
    }
    assert!(!hardened || a.unstopped == 0);
    assert_eq!(a.entries_trusted, r.flags & DMA_FLAG_OVERFLOW == 0);
    if let Some((base, len)) = a.scanout {
        let (ptr, size) = fb.expect("a scanout with no framebuffer");
        assert!(base % 4096 == 0 && len % 4096 == 0 && len > 0);
        assert!(base <= ptr && ptr + size <= base + len && base + len - (ptr + size) < 4096);
        assert!(used.iter().any(|m| m.reason == DMA_REASON_SCANOUT));
    }
});
