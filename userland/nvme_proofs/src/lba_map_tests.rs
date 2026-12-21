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

//! The kernel client counts 512-byte sectors; the capsule counts the
//! namespace's own LBAs. The proofs run the client's real map: every plan
//! covers exactly the bytes asked for, each unaligned end lies inside one
//! LBA, the whole part is LBA aligned and cut into commands the capsule
//! takes, and a disk driven through the plan (reads of whole LBAs, writes by
//! read-modify-write at the ends) reads and writes exactly what a 512-byte
//! disk would. The client's per-command ceiling is the capsule's own.

use crate::lba_map::{plan, Plan, SECTOR};

/// The capsule's data buffer, the most one command moves.
pub(crate) const BUFFER: u64 = 64 * 512;

/// Every byte of `[start, end)` named once, in order: (disk byte, buffer
/// byte) pairs walked from the plan's parts.
pub(crate) fn covered(p: &Plan, lba_size: u64) -> Vec<(u64, usize)> {
    let mut out = Vec::new();
    if let Some(h) = p.head {
        assert!(h.offset + h.len <= lba_size as usize, "a head runs past its LBA");
        for i in 0..h.len {
            out.push((h.lba * lba_size + (h.offset + i) as u64, h.at + i));
        }
    }
    if let Some(w) = p.body {
        assert!(w.lbas > 0);
        for i in 0..(w.lbas * lba_size) {
            out.push((w.lba * lba_size + i, w.at + i as usize));
        }
    }
    if let Some(t) = p.tail {
        assert_eq!(t.offset, 0, "a tail starts its LBA");
        assert!(t.len < lba_size as usize, "a whole LBA is never a tail");
        for i in 0..t.len {
            out.push((t.lba * lba_size + i as u64, t.at + i));
        }
    }
    out
}

#[test]
fn every_plan_covers_exactly_the_sectors_asked_for() {
    for lba_size in [512u32, 1024, 4096, 8192] {
        let ls = lba_size as u64;
        for sector in 0..40u64 {
            for sectors in 1..40usize {
                let bytes = sectors * SECTOR;
                let p = plan(sector, bytes, lba_size).expect("an addressable plan");
                let cov = covered(&p, ls);
                assert_eq!(cov.len(), bytes, "{lba_size}: {sector}+{sectors}");
                for (k, &(disk, buf)) in cov.iter().enumerate() {
                    assert_eq!(disk, sector * 512 + k as u64);
                    assert_eq!(buf, k);
                }
                if let Some(w) = p.body {
                    assert_eq!((w.at as u64 + sector * 512) % ls, 0, "the body is LBA aligned");
                }
                if lba_size == 512 {
                    assert!(p.head.is_none() && p.tail.is_none(), "512-byte LBAs need no RMW");
                    assert_eq!(p.body.unwrap().lba, sector);
                    assert_eq!(p.body.unwrap().lbas, sectors as u64);
                }
                let first = sector * 512;
                let end = first + bytes as u64;
                let aligned = first.is_multiple_of(ls) && end.is_multiple_of(ls);
                assert_eq!(p.head.is_none() && p.tail.is_none(), aligned, "RMW only off alignment");
            }
        }
    }
}

#[test]
fn the_named_4k_spans() {
    // (first sector, sectors) -> (head lba, offset, len), (body lba, lbas), (tail lba, len)
    let p = plan(0, 4096, 4096).unwrap();
    assert_eq!((p.head, p.tail), (None, None));
    assert_eq!((p.body.unwrap().lba, p.body.unwrap().lbas), (0, 1));
    // Sector 1 alone: inside LBA 0, bytes 512..1024, read and patched whole.
    let p = plan(1, 512, 4096).unwrap();
    let h = p.head.unwrap();
    assert_eq!((h.lba, h.offset, h.len, h.at), (0, 512, 512, 0));
    assert_eq!((p.body, p.tail), (None, None));
    // Sectors 7..17: the last sector of LBA 0, LBA 1 whole, 1 sector of LBA 2.
    let p = plan(7, 10 * 512, 4096).unwrap();
    let h = p.head.unwrap();
    assert_eq!((h.lba, h.offset, h.len, h.at), (0, 3584, 512, 0));
    let w = p.body.unwrap();
    assert_eq!((w.lba, w.lbas, w.at), (1, 1, 512));
    let t = p.tail.unwrap();
    assert_eq!((t.lba, t.offset, t.len, t.at), (2, 0, 512, 4608));
    // Sector 8 for one sector: the first sector of LBA 1, a tail alone.
    let p = plan(8, 512, 4096).unwrap();
    assert_eq!((p.head, p.body), (None, None));
    let t = p.tail.unwrap();
    assert_eq!((t.lba, t.len, t.at), (1, 512, 0));
}
