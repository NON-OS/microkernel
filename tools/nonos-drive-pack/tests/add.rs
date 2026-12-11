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

//! --add: a host file put beside the tree, its missing directories made,
//! and a path the tree already holds refused.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use nonos_pkg_drive::layout::HEADER_BYTES;
use nonos_pkg_drive::{Header, Kind, Table};

fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("nonos-drive-add-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(d.join("src/bin")).unwrap();
    fs::write(d.join("src/bin/rustc"), b"\x7fELF").unwrap();
    fs::write(d.join("pip.whl"), b"PK\x03\x04wheel").unwrap();
    d
}

fn pack(d: &Path, add: &str) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_nonos-drive-pack"))
        .args([d.join("src").to_str().unwrap(), d.join("o.img").to_str().unwrap(), "--serial", "1", "--add", add])
        .output()
        .unwrap()
}

#[test]
fn an_added_file_sits_under_made_directories() {
    let d = scratch("ok");
    let run = pack(&d, &format!("python/wheels/pip.whl={}", d.join("pip.whl").display()));
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let img = fs::read(d.join("o.img")).unwrap();
    let h = Header::parse(&img[..HEADER_BYTES]).unwrap();
    let table = Table::check(&h, img[h.table_off as usize..(h.table_off + h.table_bytes) as usize].to_vec()).unwrap();
    let paths: Vec<&[u8]> = (0..table.len()).map(|i| table.entry(i).unwrap().path).collect();
    assert_eq!(paths, [&b"bin"[..], b"bin/rustc", b"python", b"python/wheels", b"python/wheels/pip.whl"]);
    assert_eq!(table.find(b"python/wheels").unwrap().kind, Kind::Dir);
    let whl = table.find(b"python/wheels/pip.whl").unwrap();
    let at = (h.data_off + whl.offset) as usize;
    assert_eq!(&img[at..at + whl.size as usize], b"PK\x03\x04wheel");
    let _ = fs::remove_dir_all(d);
}

#[test]
fn a_held_path_or_a_climbing_dest_is_refused() {
    let d = scratch("bad");
    let whl = d.join("pip.whl");
    for (add, says) in [
        (format!("bin/rustc={}", whl.display()), "already holds"),
        (format!("bin/rustc/x={}", whl.display()), "not a directory"),
        (format!("../x={}", whl.display()), "no empty, . or .."),
        (format!("/x={}", whl.display()), "no empty, . or .."),
        ("x".to_string(), "not DEST=FILE"),
    ] {
        let run = pack(&d, &add);
        assert!(!run.status.success(), "{add} packed");
        assert!(String::from_utf8_lossy(&run.stderr).contains(says), "{add}: {}", String::from_utf8_lossy(&run.stderr));
    }
    let _ = fs::remove_dir_all(d);
}
