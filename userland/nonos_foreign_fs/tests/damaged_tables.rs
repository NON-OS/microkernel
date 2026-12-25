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

//! Damaged ext4 directory tables a write meets: the inputs of the volumes
//! fuzz target kept in its corpus as ext4-damaged-record-*, each replayed
//! here as the target runs it, on the same image with the same bytes
//! changed. A write into a directory whose records do not add up is refused
//! as damage, and nothing is written into that block.

#[path = "../fuzz/fuzz_targets/disk.rs"]
mod disk;
#[path = "../fuzz/fuzz_targets/rounds.rs"]
mod rounds;
#[path = "common/sparse.rs"]
mod sparse;

use std::collections::BTreeMap;

use disk::Disk;
use nonos_foreign_fs::ext4::Ext4;
use nonos_foreign_fs::part::{partitions, Window};
use nonos_foreign_fs::FsError;
use rounds::{read_all, write_all};
use sparse::Image;

/// fuzz_targets/images.rs's images, in the order the first byte picks.
const IMAGES: [&str; 9] = [
    "fat12",
    "fat16",
    "fat32",
    "exfat",
    "ext4_1k",
    "ext4_4k",
    "ntfs",
    "gpt_fat16_fat12",
    "mbr_fat32",
];

const DAMAGED: FsError = FsError::Corrupt("a directory record");

/// The kept inputs, by name.
fn inputs() -> Vec<(String, Vec<u8>)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/fuzz/corpus/volumes");
    let mut out: Vec<_> = std::fs::read_dir(dir)
        .expect("the corpus")
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("ext4-damaged-record-"))
        .map(|n| {
            let bytes = std::fs::read(format!("{dir}/{n}")).expect("an input");
            (n, bytes)
        })
        .collect();
    out.sort();
    out
}

/// The drive an input describes, as the target builds it.
fn drive(data: &[u8]) -> (Disk, bool) {
    let (&pick, rest) = data.split_first().expect("a pick byte");
    let name = IMAGES[(pick & 0x7f) as usize % IMAGES.len()];
    let base: &'static [u8] = Box::leak(Image::load(name).bytes.into_boxed_slice());
    let mut disk = Disk { base, over: BTreeMap::new() };
    for c in rest.chunks_exact(5) {
        disk.poke(u32::from_le_bytes([c[0], c[1], c[2], c[3]]) as u64, c[4]);
    }
    (disk, pick & 0x80 != 0)
}

#[test]
fn every_kept_input_runs_through_the_target_whole() {
    let all = inputs();
    assert!(all.len() >= 16, "{} inputs kept", all.len());
    for (name, data) in all {
        let (mut disk, writes) = drive(&data);
        assert!(writes, "{name}: the input writes");
        if let Ok(parts) = partitions(&mut disk) {
            for p in parts.into_iter().take(4) {
                if let Ok(w) = Window::new(&mut disk, p.first, p.sectors) {
                    read_all(w);
                }
            }
        }
        read_all(&mut disk);
        write_all(&mut disk, data.len() < 6);
    }
}

#[test]
fn a_write_into_a_damaged_record_is_refused_as_damage() {
    for (name, data) in inputs() {
        let (mut disk, _) = drive(&data);
        let Ok(mut v) = Ext4::mount(&mut disk) else { panic!("{name}: no ext4 volume") };
        let file = v.write_file("/fuzz.bin", &[7u8; 3000]);
        let dir = v.mkdir("/fuzzdir");
        assert!(
            file == Err(DAMAGED) || dir == Err(DAMAGED),
            "{name}: the file {file:?}, the folder {dir:?}"
        );
    }
}
