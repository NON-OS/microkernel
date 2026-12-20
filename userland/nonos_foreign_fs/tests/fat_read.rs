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

//! FAT12, FAT16 and FAT32 images made by mkfs.vfat and mtools
//! (testimages/make_fat.sh), read back through the crate: every name, every
//! byte, and every refusal a path can earn.

#[path = "common/sparse.rs"]
mod sparse;
#[path = "common/stream.rs"]
mod stream;
#[path = "common/tree.rs"]
mod tree;

use nonos_foreign_fs::fat::{Fat, Width};
use nonos_foreign_fs::FsError;
use sparse::Image;
use stream::stream;
use tree::files;

const IMAGES: [(&str, Width); 3] =
    [("fat12", Width::Fat12), ("fat16", Width::Fat16), ("fat32", Width::Fat32)];

fn mount(name: &str) -> Fat<Image> {
    Fat::mount(Image::load(name)).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

#[test]
fn each_image_mounts_as_the_width_mkfs_made() {
    for (name, width) in IMAGES {
        assert_eq!(mount(name).width(), width, "{name}");
    }
}

#[test]
fn every_file_reads_back_byte_for_byte() {
    for (name, _) in IMAGES {
        let mut fat = mount(name);
        for (path, want) in files() {
            let e = fat.stat(&path).unwrap_or_else(|e| panic!("{name} {path}: {e:?}"));
            assert_eq!(e.size as usize, want.len(), "{name} {path}");
            let mut got = vec![0u8; want.len() + 7];
            let n = fat.read(&path, 0, &mut got).expect("read");
            assert_eq!(&got[..n], &want[..], "{name} {path}");
        }
    }
}

#[test]
fn reads_at_any_offset_cross_clusters_and_stop_at_the_size() {
    let want = stream(1, 30_000);
    for (name, _) in IMAGES {
        let mut fat = mount(name);
        for (at, len) in [(0, 1), (511, 2), (2047, 4099), (12_345, 9_999), (29_990, 100)] {
            let mut got = vec![0u8; len];
            let n = fat.read("/Dir/Sub/deep.bin", at as u64, &mut got).expect("read");
            let end = (at + len).min(want.len());
            assert_eq!(&got[..n], &want[at..end], "{name} at {at} len {len}");
        }
        assert_eq!(fat.read("/Dir/Sub/deep.bin", 30_000, &mut [0; 8]), Ok(0), "{name}");
    }
}

#[test]
fn listings_hold_the_names_mtools_wrote_and_no_deleted_one() {
    for (name, _) in IMAGES {
        let mut fat = mount(name);
        let mut root: Vec<String> =
            fat.list("/").expect("root").into_iter().map(|e| e.name).collect();
        root.sort();
        let mut want = vec![
            "Dir",
            "Long File Name With Spaces.txt",
            "empty.txt",
            "frag.bin",
            "gap_b.bin",
            "hello.txt",
            "lower.txt",
            "many",
            "Ünïcödé €.txt",
        ];
        want.sort();
        assert_eq!(root, want, "{name}");
        assert_eq!(fat.list("/many").expect("many").len(), 40, "{name}");
        let sub = fat.list("/Dir").expect("Dir");
        assert!(sub.len() == 1 && sub[0].name == "Sub" && sub[0].dir, "{name}: {sub:?}");
    }
}

#[test]
fn a_lookup_ignores_case_as_fat_does() {
    for (name, _) in IMAGES {
        let mut fat = mount(name);
        assert_eq!(fat.stat("/HELLO.TXT").map(|e| e.size), Ok(24), "{name}");
        assert_eq!(fat.stat("dir/SUB/Deep.BIN").map(|e| e.size), Ok(30_000), "{name}");
        assert!(fat.stat("/ünïCÖDÉ €.TXT").is_ok(), "{name}");
    }
}

#[test]
fn a_wrong_path_is_refused_by_name() {
    for (name, _) in IMAGES {
        let mut fat = mount(name);
        assert_eq!(fat.stat("/nothing"), Err(FsError::NotFound), "{name}");
        assert_eq!(fat.stat("/gap_a.bin"), Err(FsError::NotFound), "{name}: deleted");
        assert_eq!(fat.stat("/hello.txt/x"), Err(FsError::NotDir), "{name}");
        assert_eq!(fat.list("/hello.txt"), Err(FsError::NotDir), "{name}");
        assert_eq!(fat.read("/Dir", 0, &mut [0; 4]), Err(FsError::IsDir), "{name}");
    }
}
