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

//! A check of an exFAT volume after a write, from the raw bytes and the
//! reader: every cluster a stream holds is marked in the allocation bitmap,
//! no cluster lies in two streams, every stream holds its length, and the
//! volume's own read-through (`health`) finds it sound.
//! Clusters marked that no stream holds are counted, not refused: a cut may
//! leave them.

use std::collections::BTreeSet;

use nonos_foreign_fs::check::Health;
use nonos_foreign_fs::exfat::ExFat;

use super::sparse::Image;

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

/// Clusters marked in use that no stream holds; panics on anything worse.
pub fn check(img: &mut Image) -> usize {
    let mut v = ExFat::mount(&mut *img).expect("mount");
    assert_eq!(v.health(), Health::Sound, "the read-through finds damage");
    let g = v.geometry();
    let cl = g.cluster_bytes as usize;
    let at = |c: u32| g.heap_offset as usize + (c as usize - 2) * cl;
    let next = |img: &Image, c: u32| u32_at(&img.bytes, g.fat_offset as usize + 4 * c as usize);
    // The root and the bitmap and up-case clusters it names.
    let mut streams: Vec<(String, u32, u64, bool)> = Vec::new();
    let mut root = Vec::new();
    let mut c = g.root;
    while (2..=g.clusters + 1).contains(&c) && root.len() < 1 << 16 {
        root.push(c);
        c = next(img, c);
    }
    let mut bitmap_at = 0;
    for &c in &root {
        for e in img.bytes[at(c)..at(c) + cl].chunks_exact(32) {
            let len = u64::from_le_bytes(e[24..32].try_into().unwrap());
            if e[0] == 0x81 || e[0] == 0x82 {
                streams.push((format!("meta {:#x}", e[0]), u32_at(e, 20), len, false));
            }
            if e[0] == 0x81 {
                bitmap_at = at(u32_at(e, 20));
            }
        }
    }
    let mut seen: BTreeSet<u32> = root.iter().copied().collect();
    let mut todo = vec![String::from("/")];
    while let Some(dir) = todo.pop() {
        let mut v = ExFat::mount(&mut *img).expect("mount");
        for e in v.list(&dir).expect("list") {
            let path = format!("{dir}{}", e.name);
            if e.dir {
                todo.push(format!("{path}/"));
            }
            if e.first != 0 {
                streams.push((path, e.first, e.size, e.contiguous));
            }
        }
    }
    for (path, first, len, run) in streams {
        let need = len.div_ceil(cl as u64) as usize;
        let mut c = first;
        for k in 0..need {
            assert!((2..=g.clusters + 1).contains(&c), "{path}: chain leaves the heap");
            assert!(
                seen.insert(c) || path.starts_with("meta"),
                "{path}: cluster {c} in two streams"
            );
            c = if run { first + k as u32 + 1 } else { next(img, c) };
        }
    }
    let used = |c: u32| img.bytes[bitmap_at + (c as usize - 2) / 8] >> ((c - 2) % 8) & 1 == 1;
    for &c in &seen {
        assert!(used(c), "cluster {c} held but not marked in the bitmap");
    }
    (2..=g.clusters + 1).filter(|&c| used(c) && !seen.contains(&c)).count()
}
