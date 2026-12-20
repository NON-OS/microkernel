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

//! An exFAT image made by mkfs.exfat and filled through exfat-fuse
//! (testimages/make_exfat.sh), read back through the crate: every name,
//! every byte, and every refusal a path can earn.

#[path = "common/sparse.rs"]
mod sparse;
#[path = "common/stream.rs"]
mod stream;
#[path = "common/tree.rs"]
mod tree;

use nonos_foreign_fs::exfat::ExFat;
use nonos_foreign_fs::FsError;
use sparse::Image;
use stream::stream;
use tree::files;

fn mount() -> ExFat<Image> {
    ExFat::mount(Image::load("exfat")).expect("mount")
}

#[test]
fn the_image_mounts_with_the_cluster_mkfs_was_asked_for() {
    assert_eq!(mount().geometry().cluster_bytes, 4096);
}

#[test]
fn every_file_reads_back_byte_for_byte() {
    let mut v = mount();
    for (path, want) in files() {
        let e = v.stat(&path).unwrap_or_else(|e| panic!("{path}: {e:?}"));
        assert_eq!(e.size as usize, want.len(), "{path}");
        let mut got = vec![0u8; want.len() + 7];
        let n = v.read(&path, 0, &mut got).expect("read");
        assert_eq!(&got[..n], &want[..], "{path}");
    }
}

#[test]
fn reads_at_any_offset_cross_clusters_and_stop_at_the_size() {
    let want = stream(1, 30_000);
    let mut v = mount();
    for (at, len) in [(0, 1), (4095, 2), (4097, 9000), (12_345, 9_999), (29_990, 100)] {
        let mut got = vec![0u8; len];
        let n = v.read("/Dir/Sub/deep.bin", at as u64, &mut got).expect("read");
        assert_eq!(&got[..n], &want[at..(at + len).min(want.len())], "at {at} len {len}");
    }
    assert_eq!(v.read("/Dir/Sub/deep.bin", 30_000, &mut [0; 8]), Ok(0));
}

#[test]
fn listings_hold_the_names_written_and_no_deleted_one() {
    let mut v = mount();
    let mut root: Vec<String> = v.list("/").expect("root").into_iter().map(|e| e.name).collect();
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
    assert_eq!(root, want);
    assert_eq!(v.list("/many").expect("many").len(), 40);
    let sub = v.list("/Dir").expect("Dir");
    assert!(sub.len() == 1 && sub[0].name == "Sub" && sub[0].dir, "{sub:?}");
}

#[test]
fn a_lookup_ignores_case_and_a_wrong_path_is_refused_by_name() {
    let mut v = mount();
    assert_eq!(v.stat("/HELLO.TXT").map(|e| e.size), Ok(24));
    assert_eq!(v.stat("dir/SUB/Deep.BIN").map(|e| e.size), Ok(30_000));
    assert!(v.stat("/ünïCÖDÉ €.TXT").is_ok());
    assert_eq!(v.stat("/nothing"), Err(FsError::NotFound));
    assert_eq!(v.stat("/gap_a.bin"), Err(FsError::NotFound));
    assert_eq!(v.stat("/hello.txt/x"), Err(FsError::NotDir));
    assert_eq!(v.list("/hello.txt"), Err(FsError::NotDir));
    assert_eq!(v.read("/Dir", 0, &mut [0; 4]), Err(FsError::IsDir));
}
