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

//! Drives built to mislead a reader: partition tables, FAT and exFAT
//! volumes cut short, with chains that loop and with fields sized past
//! anything the drive holds. Each case is a test image with bytes changed
//! (and a checksum the change broke sealed again, so the field itself is
//! what is met) or cut short. The host tests read each through `Guard`,
//! which counts any read past the end and gives no more than `BUDGET`
//! reads, so a reader that went round for ever would stop and be caught;
//! fuzz/corpus/volumes holds each that is not cut as a fuzz input
//! (tests/hostile.rs).

use nonos_foreign_fs::exfat::ExFat;
use nonos_foreign_fs::fat::Fat;
use nonos_foreign_fs::{FsError, Sectors, SECTOR};

/// Reads one case may make. A sound image is looked at and walked in a
/// few thousand.
pub const BUDGET: u64 = 100_000;

/// A drive that counts its reads and refuses, and counts, any past its end.
pub struct Guard {
    pub bytes: Vec<u8>,
    pub reads: u64,
    pub past_end: u64,
}

impl Guard {
    pub fn new(bytes: Vec<u8>) -> Guard {
        Guard { bytes, reads: 0, past_end: 0 }
    }
}

impl Sectors for Guard {
    fn read(&mut self, lba: u64, out: &mut [u8]) -> Result<(), FsError> {
        let at = (lba as usize).checked_mul(SECTOR);
        let Some(src) = at.and_then(|at| self.bytes.get(at..at.checked_add(out.len())?)) else {
            self.past_end += 1;
            return Err(FsError::Device);
        };
        self.reads += 1;
        if self.reads > BUDGET {
            return Err(FsError::Device);
        }
        out.copy_from_slice(src);
        Ok(())
    }

    fn count(&self) -> u64 {
        (self.bytes.len() / SECTOR) as u64
    }
}

/// What a case must come to.
#[derive(Debug, Clone, Copy)]
pub enum Reach {
    /// The drive is refused at its first look: "This drive can't be read".
    Look,
    /// The drive opens, and listing this folder is refused.
    List(&'static str),
    /// The drive opens, and reading this file at this offset is refused.
    Read(&'static str, u64),
    /// Whatever it opens to, every answer comes back within bounds.
    Bounded,
}

pub struct Case {
    pub name: &'static str,
    pub image: &'static str,
    pub bytes: Vec<u8>,
    pub reach: Reach,
}

const FILL: u64 = 1 << 63;

/// A test image, rebuilt from its sparse file in `dir`.
pub fn load(dir: &str, name: &str) -> Vec<u8> {
    let path = format!("{dir}/{name}.sparse");
    let raw = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let le = |at: usize| u64::from_le_bytes(raw[at..at + 8].try_into().unwrap());
    let mut bytes = vec![0u8; le(8) as usize * SECTOR];
    let mut at = 16;
    while at < raw.len() {
        let lba = (le(at) & !FILL) as usize;
        let sector = &mut bytes[lba * SECTOR..(lba + 1) * SECTOR];
        if le(at) & FILL != 0 {
            sector.fill(raw[at + 8]);
            at += 9;
        } else {
            sector.copy_from_slice(&raw[at + 8..at + 8 + SECTOR]);
            at += 8 + SECTOR;
        }
    }
    bytes
}

fn put(b: &mut [u8], at: u64, v: &[u8]) {
    b[at as usize..at as usize + v.len()].copy_from_slice(v);
}

fn u32_at(b: &[u8], at: u64) -> u32 {
    u32::from_le_bytes(b[at as usize..at as usize + 4].try_into().unwrap())
}

fn u64_at(b: &[u8], at: u64) -> u64 {
    u64::from_le_bytes(b[at as usize..at as usize + 8].try_into().unwrap())
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg());
        }
    }
    !crc
}

/// Each GPT header, primary and backup, and its array changed by `edit`,
/// then sealed again: the CRCs are not what refuses it.
fn gpt_edit(b: &mut [u8], edit: impl Fn(&mut [u8], &mut [u8])) {
    let last = (b.len() / SECTOR - 1) as u64;
    for at in [1, last] {
        let h = at * SECTOR as u64;
        let array_at = u64_at(b, h + 72) * SECTOR as u64;
        let array_len = u32_at(b, h + 80) as u64 * u32_at(b, h + 84) as u64;
        let mut header = b[h as usize..h as usize + SECTOR].to_vec();
        let mut array = b[array_at as usize..(array_at + array_len) as usize].to_vec();
        edit(&mut header, &mut array);
        put(b, array_at, &array);
        if array.len() as u64 == array_len {
            header[88..92].copy_from_slice(&crc32(&array).to_le_bytes());
        }
        let size = (u32_at(&header, 12) as usize).min(SECTOR);
        header[16..20].fill(0);
        let sum = crc32(&header[..size]);
        header[16..20].copy_from_slice(&sum.to_le_bytes());
        put(b, h, &header);
    }
}

/// The exFAT boot region's checksum sector written again for its sectors
/// 0 to 10, as mkfs leaves it.
fn exfat_seal(b: &mut [u8]) {
    let sum = b[..11 * SECTOR].iter().enumerate().fold(0u32, |s, (i, &v)| match i {
        106 | 107 | 112 => s,
        _ => s.rotate_right(1).wrapping_add(v as u32),
    });
    for k in 0..128u64 {
        put(b, 11 * SECTOR as u64 + k * 4, &sum.to_le_bytes());
    }
}

/// Where the file entry of `name` sits in the exFAT root, and how many
/// entries its set holds after it.
fn exfat_set(b: &[u8], name: &str) -> (u64, usize) {
    let mut v = ExFat::mount(Guard::new(b.to_vec())).expect("exFAT mounts");
    let g = v.geometry();
    let root = g.heap_offset + (g.root as u64 - 2) * g.cluster_bytes as u64;
    let want: Vec<u16> = name.encode_utf16().collect();
    let _ = v.list("/");
    for k in 0..g.cluster_bytes as u64 / 32 {
        let at = root + k * 32;
        if b[at as usize] != 0x85 {
            continue;
        }
        let count = b[at as usize + 1] as usize;
        let units: Vec<u16> = (2..=count as u64)
            .flat_map(|n| (0..15).map(move |u| at + n * 32 + 2 + u * 2))
            .map(|o| u16::from_le_bytes([b[o as usize], b[o as usize + 1]]))
            .take(want.len())
            .collect();
        if units == want {
            return (at, count);
        }
    }
    panic!("no set for {name} in the exFAT root")
}

/// The set at `at` with its `count` secondaries sealed again.
fn exfat_reseal_set(b: &mut [u8], at: u64, count: usize) {
    let end = at as usize + (count + 1) * 32;
    let sum = b[at as usize..end].iter().enumerate().fold(0u16, |s, (i, &v)| match i {
        2 | 3 => s,
        _ => s.rotate_right(1).wrapping_add(v as u16),
    });
    put(b, at + 2, &sum.to_le_bytes());
}

/// The clusters of a FAT chain from `first`, as the table of `b` holds it.
fn fat32_chain(b: &[u8], fat_at: u64, first: u32) -> Vec<u32> {
    let mut out = vec![first];
    loop {
        let next = u32_at(b, fat_at + *out.last().unwrap() as u64 * 4) & 0x0FFF_FFFF;
        if !(2..0x0FFF_FFF8).contains(&next) || out.len() > 1 << 16 {
            return out;
        }
        out.push(next);
    }
}

/// The 32-byte entry of the 8.3 name `short` in a FAT directory at `dir`.
fn fat_entry(b: &[u8], dir: u64, short: &[u8; 11]) -> u64 {
    (0..4096 / 32)
        .map(|k| dir + k * 32)
        .find(|&at| &b[at as usize..at as usize + 11] == short)
        .unwrap_or_else(|| panic!("no entry {:?}", String::from_utf8_lossy(short)))
}

pub fn cases(dir: &str) -> Vec<Case> {
    let mut out = Vec::new();
    let mut add = |name, image: &'static str, reach, change: &dyn Fn(&mut Vec<u8>)| {
        let mut bytes = load(dir, image);
        change(&mut bytes);
        out.push(Case { name, image, bytes, reach });
    };

    // Partition tables.
    add("mbr-partition-past-the-drive", "mbr_fat32", Reach::Look, &|b| {
        put(b, 446 + 12, &0xFFFF_0000u32.to_le_bytes());
    });
    add("mbr-partition-starts-past-the-drive", "mbr_fat32", Reach::Look, &|b| {
        put(b, 446 + 8, &0xFFFF_FF00u32.to_le_bytes());
    });
    add("mbr-drive-cut-short", "mbr_fat32", Reach::Look, &|b| b.truncate(4096 * SECTOR));
    add("gpt-entry-array-oversized", "gpt_fat16_fat12", Reach::Look, &|b| {
        gpt_edit(b, |h, _| h[80..84].copy_from_slice(&0x7FFF_FFFFu32.to_le_bytes()));
    });
    add("gpt-entry-array-past-the-drive", "gpt_fat16_fat12", Reach::Look, &|b| {
        gpt_edit(b, |h, _| h[72..80].copy_from_slice(&(1u64 << 40).to_le_bytes()));
    });
    add("gpt-header-size-oversized", "gpt_fat16_fat12", Reach::Look, &|b| {
        gpt_edit(b, |h, _| h[12..16].copy_from_slice(&0xFFFFu32.to_le_bytes()));
    });
    add("gpt-entry-entry-size-zero", "gpt_fat16_fat12", Reach::Look, &|b| {
        gpt_edit(b, |h, _| h[84..88].copy_from_slice(&0u32.to_le_bytes()));
    });
    add("gpt-partition-past-the-usable-sectors", "gpt_fat16_fat12", Reach::Look, &|b| {
        gpt_edit(b, |_, a| a[40..48].copy_from_slice(&(1u64 << 40).to_le_bytes()));
    });
    add("gpt-partition-ends-before-it-starts", "gpt_fat16_fat12", Reach::Look, &|b| {
        gpt_edit(b, |_, a| a[40..48].copy_from_slice(&100u64.to_le_bytes()));
    });
    add("gpt-drive-cut-short", "gpt_fat16_fat12", Reach::Look, &|b| b.truncate(1000 * SECTOR));

    // FAT boot sectors and roots.
    add("fat32-volume-larger-than-the-drive", "fat32", Reach::Look, &|b| {
        put(b, 32, &u32::MAX.to_le_bytes());
    });
    add("fat32-table-size-oversized", "fat32", Reach::Look, &|b| {
        put(b, 36, &u32::MAX.to_le_bytes());
    });
    add("fat32-root-cluster-past-the-heap", "fat32", Reach::Look, &|b| {
        put(b, 44, &0x0FFF_FFF0u32.to_le_bytes());
    });
    add("fat32-root-cluster-zero", "fat32", Reach::Look, &|b| put(b, 44, &0u32.to_le_bytes()));
    add("fat12-reserved-sectors-oversized", "fat12", Reach::Look, &|b| {
        put(b, 14, &0xFFFFu16.to_le_bytes());
    });
    add("fat16-no-tables", "fat16", Reach::Look, &|b| b[16] = 0);
    add("fat32-root-chain-loops-on-itself", "fat32", Reach::Look, &|b| {
        let fat_at = 32 * 512;
        let last = *fat32_chain(b, fat_at, 2).last().unwrap();
        put(b, fat_at + last as u64 * 4, &2u32.to_le_bytes());
    });
    add("fat32-root-chain-runs-past-the-heap", "fat32", Reach::Look, &|b| {
        put(b, 32 * 512 + 2 * 4, &0x0FFF_FF00u32.to_le_bytes());
    });
    add("fat12-drive-cut-short", "fat12", Reach::Look, &|b| b.truncate(b.len() / 2));
    add("fat16-drive-cut-to-its-boot-sector", "fat16", Reach::Look, &|b| b.truncate(SECTOR));

    // FAT folders and files deeper down.
    add("fat32-folder-chain-loops", "fat32", Reach::List("/many"), &|b| {
        let mut v = Fat::mount(Guard::new(b.clone())).expect("fat32 mounts");
        let (g, first) = (v.geometry(), v.stat("/many").expect("many").first);
        let chain = fat32_chain(b, g.fat_offset, first);
        put(b, g.fat_offset + *chain.last().unwrap() as u64 * 4, &first.to_le_bytes());
    });
    add("fat32-folder-is-its-own-parent", "fat32", Reach::Bounded, &|b| {
        let g = Fat::mount(Guard::new(b.clone())).expect("fat32 mounts").geometry();
        let at = fat_entry(b, g.data_offset, b"DIR        ");
        put(b, at + 20, &0u16.to_le_bytes());
        put(b, at + 26, &2u16.to_le_bytes());
    });
    add("fat32-file-larger-than-its-chain", "fat32", Reach::Read("/frag.bin", 0xFFFF_0000), &|b| {
        let g = Fat::mount(Guard::new(b.clone())).expect("fat32 mounts").geometry();
        let at = fat_entry(b, g.data_offset, b"FRAG    BIN");
        put(b, at + 28, &u32::MAX.to_le_bytes());
    });
    add("fat32-file-chain-runs-past-the-heap", "fat32", Reach::Read("/frag.bin", 0), &|b| {
        let mut v = Fat::mount(Guard::new(b.clone())).expect("fat32 mounts");
        let (g, first) = (v.geometry(), v.stat("/frag.bin").expect("frag").first);
        put(b, g.fat_offset + first as u64 * 4, &(g.clusters + 10).to_le_bytes());
    });

    // exFAT boot regions, sealed again after each change.
    let sealed = |at: u64, v: Vec<u8>| {
        move |b: &mut Vec<u8>| {
            put(b, at, &v);
            exfat_seal(b);
        }
    };
    add(
        "exfat-volume-larger-than-the-drive",
        "exfat",
        Reach::Look,
        &sealed(72, u64::MAX.to_le_bytes().to_vec()),
    );
    add(
        "exfat-cluster-count-oversized",
        "exfat",
        Reach::Look,
        &sealed(92, 0xFFFF_FFF0u32.to_le_bytes().to_vec()),
    );
    add(
        "exfat-table-past-the-heap",
        "exfat",
        Reach::Look,
        &sealed(80, 0xFFFF_FF00u32.to_le_bytes().to_vec()),
    );
    add(
        "exfat-heap-past-the-volume",
        "exfat",
        Reach::Look,
        &sealed(88, 0xFFFF_0000u32.to_le_bytes().to_vec()),
    );
    add(
        "exfat-root-cluster-past-the-heap",
        "exfat",
        Reach::Look,
        &sealed(96, u32::MAX.to_le_bytes().to_vec()),
    );
    add("exfat-cluster-size-oversized", "exfat", Reach::Look, &sealed(109, vec![30]));
    add("exfat-boot-checksum-broken", "exfat", Reach::Look, &|b| b[100] ^= 1);
    add("exfat-root-chain-loops-on-itself", "exfat", Reach::Look, &|b| {
        let g = ExFat::mount(Guard::new(b.clone())).expect("exFAT mounts").geometry();
        put(b, g.fat_offset + g.root as u64 * 4, &g.root.to_le_bytes());
    });
    add("exfat-root-chain-runs-past-the-heap", "exfat", Reach::Look, &|b| {
        let g = ExFat::mount(Guard::new(b.clone())).expect("exFAT mounts").geometry();
        put(b, g.fat_offset + g.root as u64 * 4, &(g.clusters + 100).to_le_bytes());
    });
    add("exfat-drive-cut-inside-its-boot-region", "exfat", Reach::Look, &|b| {
        b.truncate(8 * SECTOR)
    });
    add("exfat-drive-cut-short", "exfat", Reach::Look, &|b| b.truncate(b.len() / 2));

    // exFAT folders, files and the root's own entries.
    add("exfat-folder-chain-loops", "exfat", Reach::List("/many"), &|b| {
        let g = ExFat::mount(Guard::new(b.clone())).expect("exFAT mounts").geometry();
        let (at, count) = exfat_set(b, "many");
        let first = u32_at(b, at + 32 + 20);
        b[at as usize + 32 + 1] &= !2;
        put(b, at + 32 + 8, &(2 * g.cluster_bytes as u64).to_le_bytes());
        put(b, at + 32 + 24, &(2 * g.cluster_bytes as u64).to_le_bytes());
        put(b, g.fat_offset + first as u64 * 4, &first.to_le_bytes());
        exfat_reseal_set(b, at, count);
    });
    add("exfat-file-larger-than-its-clusters", "exfat", Reach::Read("/frag.bin", 1 << 40), &|b| {
        let (at, count) = exfat_set(b, "frag.bin");
        put(b, at + 32 + 8, &u64::MAX.to_le_bytes());
        put(b, at + 32 + 24, &u64::MAX.to_le_bytes());
        exfat_reseal_set(b, at, count);
    });
    add("exfat-name-length-oversized", "exfat", Reach::Bounded, &|b| {
        let (at, count) = exfat_set(b, "hello.txt");
        b[at as usize + 32 + 3] = 255;
        exfat_reseal_set(b, at, count);
    });
    add("exfat-set-runs-past-its-folder", "exfat", Reach::Bounded, &|b| {
        let (at, _) = exfat_set(b, "hello.txt");
        b[at as usize + 1] = 18;
        exfat_reseal_set(b, at, 18);
    });
    add("exfat-up-case-table-oversized", "exfat", Reach::Bounded, &|b| {
        oversize_root_entry(b, 0x82);
    });
    add("exfat-bitmap-oversized", "exfat", Reach::Bounded, &|b| {
        oversize_root_entry(b, 0x81);
    });
    out
}

/// The root's entry of type `kind` (bitmap or up-case table) pointed past
/// the heap with the largest length.
fn oversize_root_entry(b: &mut [u8], kind: u8) {
    let g = ExFat::mount(Guard::new(b.to_vec())).expect("exFAT mounts").geometry();
    let root = g.heap_offset + (g.root as u64 - 2) * g.cluster_bytes as u64;
    let at =
        (0..g.cluster_bytes as u64 / 32).map(|k| root + k * 32).find(|&a| b[a as usize] == kind);
    let at = at.expect("a root entry of that kind");
    put(b, at + 20, &u32::MAX.to_le_bytes());
    put(b, at + 24, &u64::MAX.to_le_bytes());
}
