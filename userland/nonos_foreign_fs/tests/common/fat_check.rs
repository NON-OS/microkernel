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

//! A check of a FAT volume after a write, from the raw bytes and the reader:
//! every copy of the table the same (but after a cut), every file and directory chain long
//! enough for its size, and no cluster in two chains. Clusters no entry
//! names are counted, not refused: a cut may leave them, and a repair
//! frees them.

use std::collections::BTreeSet;

use nonos_foreign_fs::fat::{Fat, Width};

use super::sparse::Image;

fn link(img: &Image, width: Width, fat_at: usize, n: u32) -> u32 {
    let n = n as usize;
    match width {
        Width::Fat12 => {
            let v = u16::from_le_bytes([
                img.bytes[fat_at + n + n / 2],
                img.bytes[fat_at + n + n / 2 + 1],
            ]) as u32;
            if n % 2 == 1 {
                v >> 4
            } else {
                v & 0xFFF
            }
        }
        Width::Fat16 => {
            u16::from_le_bytes([img.bytes[fat_at + 2 * n], img.bytes[fat_at + 2 * n + 1]]) as u32
        }
        Width::Fat32 => {
            u32::from_le_bytes(img.bytes[fat_at + 4 * n..][..4].try_into().unwrap()) & 0x0FFF_FFFF
        }
    }
}

/// Clusters in use that no entry reaches; panics on anything worse. With
/// `cut`, the copies of the table may differ: a cut between two copies
/// leaves them so, and the first, which readers use, is the one checked.
pub fn check(img: &mut Image, cut: bool) -> usize {
    let (g, width) = {
        let fat = Fat::mount(&mut *img).expect("mount");
        (fat.geometry(), fat.width())
    };
    let (at, len) = (g.fat_offset as usize, g.fat_bytes as usize);
    let copies = img.bytes[16] as usize;
    for c in (1..copies).filter(|_| !cut) {
        assert!(
            img.bytes[at..at + len] == img.bytes[at + c * len..at + (c + 1) * len],
            "FAT copy {c} differs"
        );
    }
    let end = match width {
        Width::Fat12 => 0xFF8,
        Width::Fat16 => 0xFFF8,
        Width::Fat32 => 0x0FFF_FFF8,
    };
    let mut seen = BTreeSet::new();
    let mut todo = vec![String::from("/")];
    let mut chains = Vec::new();
    while let Some(dir) = todo.pop() {
        let mut fat = Fat::mount(&mut *img).expect("mount");
        for e in fat.list(&dir).expect("list") {
            let path = format!("{}{}", dir, e.name);
            if e.dir {
                todo.push(format!("{path}/"));
            }
            chains.push((path, e.first, e.size, e.dir));
        }
    }
    if let nonos_foreign_fs::fat::Root::Chain(c) = g.root {
        chains.push(("/".into(), c, 0, true));
    }
    for (path, first, size, dir) in chains {
        let mut c = first;
        let mut n = 0u64;
        while c >= 2 && c < end {
            assert!(seen.insert(c), "{path}: cluster {c} in two chains");
            n += 1;
            c = link(img, width, at, c);
            assert!(c != 0, "{path}: chain runs into a free cluster");
        }
        if !dir {
            assert!(
                n * g.cluster_bytes as u64 >= size as u64,
                "{path}: chain shorter than its size"
            );
        }
    }
    (2..=g.clusters + 1).filter(|&c| link(img, width, at, c) != 0 && !seen.contains(&c)).count()
}
