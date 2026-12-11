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

//! Packing into memory, and reading back as the reader of a drive does: every
//! chunk checked against its group, every group against the list.

#![allow(dead_code)]

pub mod dev;

use std::io::Cursor;

use nonos_pkg_drive::groups::Group;
use nonos_pkg_drive::layout::{CHUNK_BYTES, HEADER_BYTES};
use nonos_pkg_drive::pack::{pack, Item, Source};
use nonos_pkg_drive::{Entry, Error, Groups, Header, Role, Table};

pub fn file(bytes: &[u8]) -> Item {
    Item::File { source: Source::Bytes(bytes.to_vec()), mode: 0o644, sha256: None }
}

pub fn dir() -> Item {
    Item::Dir { mode: 0o755 }
}

pub fn image(items: &[(&str, Item)]) -> Vec<u8> {
    let items: Vec<(Vec<u8>, Item)> = items.iter().map(|(p, i)| (p.as_bytes().to_vec(), i.clone())).collect();
    let mut out = Cursor::new(Vec::new());
    pack(&items, Role::Packages, "test", 1, &mut out).expect("pack");
    out.into_inner()
}

pub struct Drive {
    pub img: Vec<u8>,
    pub h: Header,
    pub groups: Groups,
    pub table: Table,
}

pub fn open(img: Vec<u8>) -> Result<Drive, Error> {
    let h = Header::parse(&img[..HEADER_BYTES])?;
    let at = |off: u64, len: u64| img[off as usize..(off + len) as usize].to_vec();
    let groups = Groups::check(&h, &at(h.groups_off, h.groups * 32))?;
    let table = Table::check(&h, at(h.table_off, h.table_bytes))?;
    Ok(Drive { img, h, groups, table })
}

impl Drive {
    /// The bytes of a file, through the checks alone.
    pub fn read(&self, e: &Entry) -> Result<Vec<u8>, Error> {
        let mut out = Vec::new();
        if e.size == 0 {
            return Ok(out);
        }
        let (first, last) = (e.offset / CHUNK_BYTES, (e.offset + e.size - 1) / CHUNK_BYTES);
        for c in first..=last {
            let g = Group::of(c);
            let (off, len) = self.groups.span(g)?;
            let at = (self.h.digests_off + off) as usize;
            let group = self.groups.group(g, &self.img[at..at + len])?;
            let start = c * CHUNK_BYTES;
            let end = (start + CHUNK_BYTES).min(self.h.data_bytes);
            let base = self.h.data_off as usize;
            let chunk = &self.img[base + start as usize..base + end as usize];
            group.chunk(c, chunk)?;
            let lo = e.offset.max(start) - start;
            let hi = (e.offset + e.size).min(end) - start;
            out.extend_from_slice(&chunk[lo as usize..hi as usize]);
        }
        Ok(out)
    }
}
