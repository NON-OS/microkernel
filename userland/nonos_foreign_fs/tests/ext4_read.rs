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

//! ext4 images made by mke2fs and debugfs (testimages/make_ext4.sh), with 1
//! KiB and 4 KiB blocks, read back through the crate: every name, every
//! byte, a second-level extent tree, an htree directory, and every refusal
//! a path can earn.

#[path = "common/sparse.rs"]
mod sparse;
#[path = "common/stream.rs"]
mod stream;
#[path = "common/tree.rs"]
mod tree;

use nonos_foreign_fs::ext4::Ext4;
use nonos_foreign_fs::FsError;
use sparse::Image;
use stream::stream;
use tree::files;

const IMAGES: [(&str, u32); 2] = [("ext4_1k", 1024), ("ext4_4k", 4096)];

fn mount(name: &str) -> Ext4<Image> {
    Ext4::mount(Image::load(name)).unwrap_or_else(|e| panic!("{name}: {e:?}"))
}

/// The tree, and what make_ext4.sh adds to it.
fn all() -> Vec<(String, Vec<u8>)> {
    let mut f = files();
    f.push(("/gap_a.bin".into(), stream(2, 9_000)));
    f.push(("/extents.bin".into(), stream(5, 40_000)));
    for i in (1..80).step_by(2) {
        f.push((format!("/s{i:02}"), vec![b's'; 1000]));
    }
    f
}

#[test]
fn each_image_mounts_with_its_block_size() {
    for (name, block) in IMAGES {
        assert_eq!(mount(name).geometry().block_bytes, block, "{name}");
    }
}

#[test]
fn every_file_reads_back_byte_for_byte() {
    for (name, _) in IMAGES {
        let mut v = mount(name);
        for (path, want) in all() {
            let e = v.stat(&path).unwrap_or_else(|e| panic!("{name} {path}: {e:?}"));
            assert_eq!(e.size as usize, want.len(), "{name} {path}");
            let mut got = vec![0u8; want.len() + 7];
            let n = v.read(&path, 0, &mut got).expect("read");
            assert_eq!(&got[..n], &want[..], "{name} {path}");
        }
    }
}

#[test]
fn a_two_level_extent_tree_reads_at_any_offset() {
    let want = stream(5, 40_000);
    for (name, _) in IMAGES {
        let mut v = mount(name);
        for (at, len) in [(0, 1), (1023, 2), (4095, 5000), (12_345, 20_000), (39_990, 100)] {
            let mut got = vec![0u8; len];
            let n = v.read("/extents.bin", at as u64, &mut got).expect("read");
            assert_eq!(&got[..n], &want[at..(at + len).min(want.len())], "{name} at {at}");
        }
    }
}

#[test]
fn listings_hold_every_name_including_an_htree_directory() {
    for (name, _) in IMAGES {
        let mut v = mount(name);
        let root: Vec<String> = v.list("/").expect("root").into_iter().map(|e| e.name).collect();
        for want in ["lost+found", "Dir", "many", "big", "Ünïcödé €.txt", "extents.bin", "s79"]
        {
            assert!(root.iter().any(|n| n == want), "{name}: no {want} in {root:?}");
        }
        assert!(!root.iter().any(|n| n == "s00"), "{name}: a removed name listed");
        assert_eq!(v.list("/many").expect("many").len(), 40, "{name}");
        let big = v.list("/big").expect("big");
        assert_eq!(big.len(), 120, "{name}");
        assert!(big.iter().all(|e| !e.dir && e.size == 0), "{name}");
        let sub = v.list("/Dir").expect("Dir");
        assert!(sub.len() == 1 && sub[0].name == "Sub" && sub[0].dir, "{name}: {sub:?}");
    }
}

#[test]
fn names_keep_case_and_a_wrong_path_is_refused_by_name() {
    for (name, _) in IMAGES {
        let mut v = mount(name);
        assert_eq!(v.stat("/HELLO.TXT"), Err(FsError::NotFound), "{name}: ext4 keeps case");
        assert_eq!(v.stat("/s00"), Err(FsError::NotFound), "{name}");
        assert_eq!(v.stat("/hello.txt/x"), Err(FsError::NotDir), "{name}");
        assert_eq!(v.list("/hello.txt"), Err(FsError::NotDir), "{name}");
        assert_eq!(v.read("/Dir", 0, &mut [0; 4]), Err(FsError::IsDir), "{name}");
    }
}
