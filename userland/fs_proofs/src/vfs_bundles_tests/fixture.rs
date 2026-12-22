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

//! Bundles made with the writer of the format and shelved as the kernel
//! lists them, and the listing form read back.

use nonos_libc::toolchain::{set_toolchains, Shelved};
use nonos_toolchain_bundle::{write, Item, Kind, Mode};

use crate::store::{OpenMode, Store};

/// The process every test opens as.
pub const OWNER: u32 = 7;

pub fn file<'a>(path: &'a str, bytes: &'a [u8]) -> Item<'a> {
    Item { path, kind: Kind::File, mode: Mode::Data, bytes, root: [0; 32] }
}

pub fn program<'a>(path: &'a str, bytes: &'a [u8]) -> Item<'a> {
    Item { path, kind: Kind::File, mode: Mode::Program, bytes, root: [0; 32] }
}

pub fn dir(path: &str) -> Item<'_> {
    Item { path, kind: Kind::Directory, mode: Mode::Directory, bytes: &[], root: [0; 32] }
}

pub fn part(name: &str, root: [u8; 32]) -> Item<'_> {
    Item { path: name, kind: Kind::Part, mode: Mode::Directory, bytes: &[], root }
}

/// The bundle `name` holding `items`, as the kernel lists and serves it.
pub fn shelved(name: &str, items: &[Item<'_>]) -> Shelved {
    let (bytes, record) = write(name, items).expect("write");
    let mut field = [0u8; 32];
    field[..name.len()].copy_from_slice(name.as_bytes());
    let body = bytes[..record.body_len as usize].to_vec();
    Shelved { name: field, root: record.root, body, refused: false }
}

/// A shelf of `bundles` and a new store over it.
pub fn store_over(bundles: Vec<Shelved>) -> Store {
    set_toolchains(bundles);
    Store::new()
}

/// `n` bytes no two windows of which match.
pub fn bytes(n: usize) -> Vec<u8> {
    (0..n).map(|i| (i % 251) as u8 ^ (i / 251) as u8).collect()
}

/// A Go toolchain: a program, a library past two chunks, a source file.
pub fn go_bundle(big: &[u8]) -> Shelved {
    let items = [
        dir("bin"),
        program("bin/go", b"\x7fELF go"),
        dir("pkg"),
        file("pkg/runtime.a", big),
        dir("src"),
        file("src/fmt.go", b"package fmt\n"),
    ];
    shelved("go", &items)
}

pub fn open_read(s: &mut Store, path: &str) -> Result<u32, crate::store::StoreError> {
    s.open(path, OWNER, OpenMode::READ)
}

/// The names of a listing, `<u8 len><name>` each.
pub fn names(raw: &[u8]) -> Vec<String> {
    let (mut out, mut at) = (Vec::new(), 0);
    while at < raw.len() {
        let n = raw[at] as usize;
        out.push(String::from_utf8(raw[at + 1..at + 1 + n].to_vec()).expect("utf8"));
        at += 1 + n;
    }
    out
}
