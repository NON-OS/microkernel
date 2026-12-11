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

//! An image packed and read back whole, and every byte of it held to its
//! digest: a flip anywhere is refused where it is read.

mod common;

use common::{dir, file, image, open};
use nonos_pkg_drive::layout::CHUNK_BYTES;
use nonos_pkg_drive::pack::{Item, Source};
use nonos_pkg_drive::{Error, Kind};

fn tree() -> Vec<(&'static str, Item)> {
    let big: Vec<u8> = (0..3 * CHUNK_BYTES + 77).map(|i| (i * 7 % 251) as u8).collect();
    vec![
        ("bin", dir()),
        ("bin/cargo", file(&big)),
        ("bin/rustc", file(b"rustc")),
        ("lib", dir()),
        ("lib/empty", file(b"")),
        ("lib/rustlib", dir()),
        ("lib/rustlib-x", file(b"between lib/rustlib and its children")),
        ("lib/rustlib/std.rlib", file(&big[..CHUNK_BYTES as usize + 1])),
        ("usr", Item::Link { target: b"/pkg".to_vec() }),
    ]
}

#[test]
fn every_file_reads_back_through_the_checks() {
    let items = tree();
    let d = open(image(&items)).expect("open");
    assert_eq!(d.table.len(), items.len());
    for (path, item) in &items {
        let e = d.table.find(path.as_bytes()).expect(path);
        if let Item::File { source: Source::Bytes(want), .. } = item {
            assert_eq!(d.read(&e).expect(path), *want, "{path}");
        }
    }
    let link = d.table.find(b"usr").unwrap();
    assert_eq!((link.kind, link.link), (Kind::Link, &b"/pkg"[..]));
    assert!(d.table.find(b"bin/rust").is_none());
}

#[test]
fn a_directory_lists_its_children_alone_past_a_sibling_that_sorts_between() {
    let d = open(image(&tree())).unwrap();
    let names = |dir: &[u8]| d.table.children(dir).map(|e| e.path.to_vec()).collect::<Vec<_>>();
    assert_eq!(names(b"lib/rustlib"), vec![b"lib/rustlib/std.rlib".to_vec()]);
    let lib = names(b"lib");
    assert_eq!(
        lib,
        vec![b"lib/empty".to_vec(), b"lib/rustlib".to_vec(), b"lib/rustlib-x".to_vec()]
    );
    assert_eq!(names(b"").len(), 3);
    assert_eq!(names(b"bin/rustc").len(), 0);
}

#[test]
fn a_model_is_found_by_its_catalogue_digest() {
    let sha = [9u8; 32];
    let m = Item::File { source: Source::Bytes(vec![1; 100]), mode: 0o444, sha256: Some(sha) };
    let d = open(image(&[("m", dir()), ("m/qwen.gguf", m)])).unwrap();
    assert_eq!(d.table.by_sha256(&sha).unwrap().path, b"m/qwen.gguf");
    assert!(d.table.by_sha256(&[8; 32]).is_none());
}

#[test]
fn a_flipped_byte_is_refused_where_it_lies() {
    let img = image(&tree());
    let d = open(img.clone()).unwrap();
    let cargo = d.table.find(b"bin/cargo").unwrap();
    let places = [
        (d.h.data_off + cargo.offset + CHUNK_BYTES + 5, "data"),
        (d.h.digests_off + 40, "a chunk digest"),
        (d.h.groups_off + 1, "the group list"),
        (d.h.table_off + 20, "the table"),
    ];
    for (at, what) in places {
        let mut bad = img.clone();
        bad[at as usize] ^= 1;
        let refused = match open(bad) {
            Err(e) => e,
            Ok(d) => d.read(&d.table.find(b"bin/cargo").unwrap()).expect_err(what),
        };
        assert_eq!(refused, Error::Digest, "{what}");
    }
}

#[test]
fn each_invalid_header_field_reports_the_cause() {
    let img = image(&tree());
    let cases = [
        (0, "Magic"),
        (8, "Version(99)"),
        (12, "Role(99)"),
        (16, "ChunkBytes(99)"),
        (20, "GroupChunks(99)"),
        (64, "Geometry"),
        (190, "Domain"),
        (220, "Reserved"),
    ];
    for (at, expected) in cases {
        let mut bad = img.clone();
        bad[at..at + 4].copy_from_slice(&99u32.to_le_bytes());
        let error = open(bad).err().expect("invalid header must fail");
        assert_eq!(format!("{error:?}"), expected, "field at byte {at}");
    }
}
