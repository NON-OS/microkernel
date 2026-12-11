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

//! The tool on a real tree: files, a nested directory, a link and a file
//! of several chunks, read back from the image through the checks of the drive.

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::Command;

use nonos_pkg_drive::groups::Group;
use nonos_pkg_drive::layout::{CHUNK_BYTES, HEADER_BYTES};
use nonos_pkg_drive::{Groups, Header, Kind, Role, Table};
use sha2::{Digest, Sha256};

fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("nonos-drive-pack-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn a_tree_packs_and_reads_back() {
    let d = scratch("tree");
    let src = d.join("src");
    fs::create_dir_all(src.join("lib/rustlib")).unwrap();
    let big: Vec<u8> = (0..2 * CHUNK_BYTES as usize + 9).map(|i| (i % 241) as u8).collect();
    fs::write(src.join("lib/rustlib/std.rlib"), &big).unwrap();
    fs::write(src.join("rustc"), b"\x7fELF").unwrap();
    symlink("lib/rustlib", src.join("sysroot")).unwrap();
    let img = d.join("out.img");
    let run = Command::new(env!("CARGO_BIN_EXE_nonos-drive-pack"))
        .args([src.to_str().unwrap(), img.to_str().unwrap(), "--role", "models", "--label", "t", "--sha256", "--serial", "3"])
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));

    let img = fs::read(img).unwrap();
    let h = Header::parse(&img[..HEADER_BYTES]).unwrap();
    assert_eq!((h.role, &h.label[..2], h.serial), (Role::Models, &b"t\0"[..], 3));
    let at = |off: u64, len: u64| img[off as usize..(off + len) as usize].to_vec();
    let groups = Groups::check(&h, &at(h.groups_off, h.groups * 32)).unwrap();
    let table = Table::check(&h, at(h.table_off, h.table_bytes)).unwrap();
    let paths: Vec<&[u8]> = (0..table.len()).map(|i| table.entry(i).unwrap().path).collect();
    assert_eq!(paths, [&b"lib"[..], b"lib/rustlib", b"lib/rustlib/std.rlib", b"rustc", b"sysroot"]);
    assert_eq!(table.find(b"sysroot").unwrap().link, b"lib/rustlib");
    assert_eq!(table.find(b"lib").unwrap().kind, Kind::Dir);

    let std = table.find(b"lib/rustlib/std.rlib").unwrap();
    assert_eq!(std.sha256, Some(Sha256::digest(&big).into()));
    let mut got = Vec::new();
    for c in std.offset / CHUNK_BYTES..=(std.offset + std.size - 1) / CHUNK_BYTES {
        let (off, len) = groups.span(Group::of(c)).unwrap();
        let g = groups.group(Group::of(c), &at(h.digests_off + off, len as u64)).unwrap();
        let end = ((c + 1) * CHUNK_BYTES).min(h.data_bytes);
        let chunk = at(h.data_off + c * CHUNK_BYTES, end - c * CHUNK_BYTES);
        g.chunk(c, &chunk).unwrap();
        got.extend_from_slice(&chunk);
    }
    let skip = (std.offset % CHUNK_BYTES) as usize;
    assert_eq!(&got[skip..skip + big.len()], &big[..]);
    let _ = fs::remove_dir_all(d);
}

#[test]
fn a_device_or_fifo_is_refused() {
    let d = scratch("fifo");
    let src = d.join("src");
    fs::create_dir_all(&src).unwrap();
    let fifo = Command::new("mkfifo").arg(src.join("p")).status();
    if !fifo.is_ok_and(|s| s.success()) {
        return;
    }
    let run = Command::new(env!("CARGO_BIN_EXE_nonos-drive-pack"))
        .args([src.to_str().unwrap(), d.join("o").to_str().unwrap(), "--serial", "1"])
        .output()
        .unwrap();
    assert!(!run.status.success());
    assert!(String::from_utf8_lossy(&run.stderr).contains("neither a file"));
    let _ = fs::remove_dir_all(d);
}
