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

//! A FAT drive is untrusted: damaged images must come back as errors, never
//! a panic, a hang or a read past the drive. Some damage is placed by hand,
//! where it would mislead a reader; the rest is bytes flipped at random over
//! the boot sector, the tables and the directories.

#[path = "common/sparse.rs"]
mod sparse;
#[path = "common/stream.rs"]
mod stream;
#[path = "common/tree.rs"]
mod tree;

use nonos_foreign_fs::fat::{Fat, Width};
use nonos_foreign_fs::FsError;
use sparse::Image;
use tree::files;

fn put32(img: &mut Image, at: u64, v: u32) {
    img.bytes[at as usize..at as usize + 4].copy_from_slice(&v.to_le_bytes());
}

/// The first cluster of frag.bin pointed at itself: refused at any offset, not
/// read as the same cluster over and over.
#[test]
fn a_chain_that_loops_is_refused() {
    let mut fat = Fat::mount(Image::load("fat32")).expect("mount");
    let first = fat.stat("/frag.bin").expect("stat").first;
    let g = fat.geometry();
    let mut img = Image::load("fat32");
    put32(&mut img, g.fat_offset + first as u64 * 4, first);
    let mut fat = Fat::mount(img).expect("mount");
    let r = fat.read("/frag.bin", 0, &mut [0u8; 100]);
    assert_eq!(r, Err(FsError::Corrupt("chain loops")));
    assert_eq!(fat.read("/frag.bin", 19_000, &mut [0u8; 100]), r);
}

#[test]
fn a_boot_sector_that_does_not_add_up_is_refused() {
    let cases: [(usize, u8, FsError); 4] = [
        (510, 0, FsError::NotThisFs),
        (12, 0, FsError::NotThisFs),
        (13, 3, FsError::NotThisFs),
        (16, 0, FsError::Corrupt("boot sector")),
    ];
    for (at, v, want) in cases {
        let mut img = Image::load("fat16");
        img.bytes[at] = v;
        assert_eq!(Fat::mount(img).err(), Some(want), "byte {at} set to {v}");
    }
}

#[test]
fn a_drive_shorter_than_its_volume_is_refused() {
    let mut img = Image::load("fat32");
    img.bytes.truncate(img.bytes.len() / 2);
    assert_eq!(Fat::mount(img).err(), Some(FsError::Corrupt("volume larger than its drive")));
}

/// Everything a caller can ask, on whatever the damage left.
fn ask_all(fat: &mut Fat<&mut Image>) {
    let _ = fat.list("/");
    let _ = fat.list("/many");
    for (path, _) in files() {
        let _ = fat.read(&path, 0, &mut [0u8; 4096]);
    }
}

#[test]
fn bytes_flipped_at_random_never_panic() {
    let mut x: u64 = 0x2545_F491_4F6C_DD1D;
    let mut rnd = move |n: usize| {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x % n as u64) as usize
    };
    let mut images: Vec<(Image, usize)> = ["fat12", "fat16", "fat32"]
        .iter()
        .map(|name| {
            let g = Fat::mount(Image::load(name)).expect("mount").geometry();
            (Image::load(name), g.data_offset as usize + 64 * g.cluster_bytes as usize)
        })
        .collect();
    for round in 0..2100 {
        let (img, meta) = &mut images[round % 3];
        let mut undo = Vec::new();
        for _ in 0..1 + rnd(8) {
            let at = if rnd(4) == 0 { rnd(512) } else { rnd(*meta) };
            undo.push((at, img.bytes[at]));
            img.bytes[at] = rnd(256) as u8;
        }
        if let Ok(mut fat) = Fat::mount(&mut *img) {
            assert!(matches!(fat.width(), Width::Fat12 | Width::Fat16 | Width::Fat32));
            ask_all(&mut fat);
        }
        for (at, was) in undo.into_iter().rev() {
            img.bytes[at] = was;
        }
    }
}
