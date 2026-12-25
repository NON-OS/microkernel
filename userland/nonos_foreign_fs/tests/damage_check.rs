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

//! The read through a FAT or exFAT volume its look makes (check.rs): each
//! test image is sound, and damage placed by hand is named. Two files given
//! the same first cluster use the same space; a folder pointed at the one
//! it is in, or at the root, contains itself; a chain cut before its file's
//! size is cut short. Each is found in a bounded number of reads, and the
//! look a drive service makes keeps the damage it found.

#[path = "common/sparse.rs"]
mod sparse;

use nonos_foreign_fs::check::{Damage, Health};
use nonos_foreign_fs::exfat::ExFat;
use nonos_foreign_fs::fat::{Fat, Root, Width};
use nonos_foreign_fs::look::{look, Look};
use sparse::Image;

const FATS: [&str; 3] = ["fat12", "fat16", "fat32"];

/// The 32-byte short entry of `name` in any directory of the image.
fn short(img: &Image, name: &[u8; 11]) -> usize {
    (0..img.bytes.len() / 32)
        .map(|k| k * 32)
        .find(|&at| &img.bytes[at..at + 11] == name && img.bytes[at + 11] & 0x0F != 0x0F)
        .unwrap_or_else(|| panic!("no entry {:?}", String::from_utf8_lossy(name)))
}

fn first_of(img: &Image, at: usize) -> u32 {
    let hi = u16::from_le_bytes([img.bytes[at + 20], img.bytes[at + 21]]) as u32;
    let lo = u16::from_le_bytes([img.bytes[at + 26], img.bytes[at + 27]]) as u32;
    hi << 16 | lo
}

fn set_first(img: &mut Image, at: usize, first: u32) {
    img.bytes[at + 20..at + 22].copy_from_slice(&((first >> 16) as u16).to_le_bytes());
    img.bytes[at + 26..at + 28].copy_from_slice(&(first as u16).to_le_bytes());
}

fn fat_health(img: &mut Image) -> Health {
    Fat::mount(&mut *img).expect("mounts").health()
}

#[test]
fn every_test_image_is_sound() {
    for name in FATS {
        assert_eq!(fat_health(&mut Image::load(name)), Health::Sound, "{name}");
    }
    let mut img = Image::load("exfat");
    assert_eq!(ExFat::mount(&mut img).expect("mounts").health(), Health::Sound);
}

#[test]
fn two_files_on_one_cluster_use_the_same_space() {
    for name in FATS {
        let mut img = Image::load(name);
        let a = first_of(&img, short(&img, b"HELLO   TXT"));
        let b = short(&img, b"LOWER   TXT");
        set_first(&mut img, b, a);
        assert_eq!(fat_health(&mut img), Health::Damaged(Damage::Shared), "{name}");
    }
}

#[test]
fn a_folder_pointed_at_its_parent_or_the_root_contains_itself() {
    for name in FATS {
        let mut img = Image::load(name);
        let parent = first_of(&img, short(&img, b"DIR        "));
        let sub = short(&img, b"SUB        ");
        set_first(&mut img, sub, parent);
        assert_eq!(fat_health(&mut img), Health::Damaged(Damage::FolderLoop), "{name}");

        let mut img = Image::load(name);
        let root = match Fat::mount(&mut img).expect("mounts").geometry().root {
            Root::Chain(c) => c,
            Root::Fixed { .. } => 0,
        };
        let sub = short(&img, b"SUB        ");
        set_first(&mut img, sub, root);
        assert_eq!(fat_health(&mut img), Health::Damaged(Damage::FolderLoop), "{name} root");
    }
}

#[test]
fn a_chain_cut_before_its_files_size_is_cut_short() {
    for name in FATS {
        let mut img = Image::load(name);
        let g = Fat::mount(&mut img).expect("mounts").geometry();
        let first = first_of(&img, short(&img, b"FRAG    BIN"));
        // The end-of-chain mark on the file's first cluster.
        let at = g.fat_offset as usize;
        let n = first as usize;
        match g.width {
            Width::Fat12 => {
                let o = at + n + n / 2;
                let v = u16::from_le_bytes([img.bytes[o], img.bytes[o + 1]]);
                let v = if n % 2 == 1 { (v & 0x000F) | 0xFFF0 } else { (v & 0xF000) | 0x0FFF };
                img.bytes[o..o + 2].copy_from_slice(&v.to_le_bytes());
            }
            Width::Fat16 => img.bytes[at + 2 * n..at + 2 * n + 2].copy_from_slice(&[0xFF, 0xFF]),
            Width::Fat32 => {
                img.bytes[at + 4 * n..at + 4 * n + 4].copy_from_slice(&0x0FFF_FFFFu32.to_le_bytes())
            }
        }
        assert!(
            matches!(fat_health(&mut img), Health::Damaged(Damage::Broken(_))),
            "{name}: {:?}",
            fat_health(&mut img)
        );
    }
}

#[test]
fn the_look_keeps_what_the_read_through_found_in_bounded_reads() {
    for name in FATS {
        let mut img = Image::load(name);
        let a = first_of(&img, short(&img, b"HELLO   TXT"));
        let b = short(&img, b"LOWER   TXT");
        set_first(&mut img, b, a);
        img.reads = 0;
        let Look::Volume(v) = look(&mut img) else { panic!("{name}: no volume") };
        assert_eq!(v.health, Health::Damaged(Damage::Shared), "{name}");
        assert!(img.reads < 4096, "{name}: {} reads", img.reads);
    }
}

/// The exFAT root's set for `name`: its File entry's offset and count.
fn exfat_set(img: &mut Image, name: &str) -> (usize, usize) {
    let g = ExFat::mount(&mut *img).expect("mounts").geometry();
    let root = (g.heap_offset + (g.root as u64 - 2) * g.cluster_bytes as u64) as usize;
    let want: Vec<u16> = name.encode_utf16().collect();
    for k in 0..g.cluster_bytes as usize / 32 {
        let at = root + k * 32;
        if img.bytes[at] != 0x85 {
            continue;
        }
        let count = img.bytes[at + 1] as usize;
        let units: Vec<u16> = (2..=count)
            .flat_map(|n| (0..15).map(move |u| at + n * 32 + 2 + u * 2))
            .map(|o| u16::from_le_bytes([img.bytes[o], img.bytes[o + 1]]))
            .take(want.len())
            .collect();
        if units == want {
            return (at, count);
        }
    }
    panic!("no set for {name}")
}

/// The set at `at` sealed again with its `count` secondaries.
fn reseal(img: &mut Image, at: usize, count: usize) {
    let end = at + (count + 1) * 32;
    let sum = img.bytes[at..end].iter().enumerate().fold(0u16, |s, (i, &v)| match i {
        2 | 3 => s,
        _ => s.rotate_right(1).wrapping_add(v as u16),
    });
    img.bytes[at + 2..at + 4].copy_from_slice(&sum.to_le_bytes());
}

/// The stream's first cluster in set `at`, set to `first`.
fn exfat_point(img: &mut Image, at: usize, count: usize, first: u32) {
    img.bytes[at + 32 + 20..at + 32 + 24].copy_from_slice(&first.to_le_bytes());
    reseal(img, at, count);
}

fn exfat_first(img: &Image, at: usize) -> u32 {
    u32::from_le_bytes(img.bytes[at + 32 + 20..at + 32 + 24].try_into().unwrap())
}

#[test]
fn exfat_files_on_one_cluster_and_a_folder_in_itself_are_named() {
    let mut img = Image::load("exfat");
    let (a, _) = exfat_set(&mut img, "hello.txt");
    let (b, count) = exfat_set(&mut img, "lower.txt");
    let first = exfat_first(&img, a);
    exfat_point(&mut img, b, count, first);
    let found = ExFat::mount(&mut img).expect("mounts").health();
    assert_eq!(found, Health::Damaged(Damage::Shared));

    let mut img = Image::load("exfat");
    let root = ExFat::mount(&mut img).expect("mounts").geometry().root;
    let (dir, count) = exfat_set(&mut img, "Dir");
    exfat_point(&mut img, dir, count, root);
    let found = ExFat::mount(&mut img).expect("mounts").health();
    assert_eq!(found, Health::Damaged(Damage::FolderLoop));
}

/// The root's entry of type `kind`: its offset.
fn exfat_table(img: &mut Image, kind: u8) -> usize {
    let g = ExFat::mount(&mut *img).expect("mounts").geometry();
    let root = (g.heap_offset + (g.root as u64 - 2) * g.cluster_bytes as u64) as usize;
    (0..g.cluster_bytes as usize / 32)
        .map(|k| root + k * 32)
        .find(|&at| img.bytes[at] == kind)
        .unwrap_or_else(|| panic!("no entry {kind:#x}"))
}

#[test]
fn exfat_a_file_laid_over_the_bitmap_or_the_up_case_table_shares_its_space() {
    for kind in [0x81, 0x82] {
        let mut img = Image::load("exfat");
        let at = exfat_table(&mut img, kind);
        let first = u32::from_le_bytes(img.bytes[at + 20..at + 24].try_into().unwrap());
        let (b, count) = exfat_set(&mut img, "lower.txt");
        exfat_point(&mut img, b, count, first);
        let found = ExFat::mount(&mut img).expect("mounts").health();
        assert_eq!(found, Health::Damaged(Damage::Shared), "{kind:#x}");
    }
}

#[test]
fn exfat_without_its_bitmap_or_up_case_table_is_damaged() {
    for kind in [0x81, 0x82] {
        let mut img = Image::load("exfat");
        let at = exfat_table(&mut img, kind);
        img.bytes[at] = kind & 0x7F;
        let found = ExFat::mount(&mut img).expect("mounts").health();
        assert!(matches!(found, Health::Damaged(Damage::Broken(_))), "{kind:#x}: {found:?}");
    }
}
