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

//! Bytes from a drive that end early, or say more than they hold, are
//! refused, never read past: every prefix of a real header, table and group
//! list, and a table whose count claims more records than it has.

mod common;

use common::{dir, file, image, open};
use nonos_pkg_drive::layout::HEADER_BYTES;
use nonos_pkg_drive::{Error, Groups, Header, Table};

fn drive() -> common::Drive {
    open(image(&[("a", dir()), ("a/b", file(b"bytes")), ("c", file(&[7; 70_000]))])).unwrap()
}

#[test]
fn every_short_header_is_refused() {
    let d = drive();
    for n in 0..HEADER_BYTES {
        assert_eq!(Header::parse(&d.img[..n]), Err(Error::Length), "{n} bytes");
    }
}

#[test]
fn every_short_table_and_group_list_is_refused() {
    let d = drive();
    let table = &d.img[d.h.table_off as usize..(d.h.table_off + d.h.table_bytes) as usize];
    for n in 0..table.len() {
        assert_eq!(Table::check(&d.h, table[..n].to_vec()), Err(Error::Length), "table {n}");
        let mut h = d.h.clone();
        h.table_bytes = n as u64;
        h.table_digest = nonos_pkg_drive::digest::table(&table[..n]);
        assert!(Table::check(&h, table[..n].to_vec()).is_err(), "table cut to {n}, digest matching");
    }
    let list = &d.img[d.h.groups_off as usize..][..d.h.groups as usize * 32];
    for n in 0..list.len() {
        assert_eq!(Groups::check(&d.h, &list[..n]), Err(Error::Length), "groups {n}");
    }
}

#[test]
fn a_count_past_the_records_is_refused() {
    let d = drive();
    let mut table = d.img[d.h.table_off as usize..(d.h.table_off + d.h.table_bytes) as usize].to_vec();
    table[0] = 200;
    let mut h = d.h.clone();
    h.table_digest = nonos_pkg_drive::digest::table(&table);
    assert!(matches!(Table::check(&h, table), Err(Error::Table(_))));
    assert_eq!(d.table.entry(d.table.len()).err(), Some(Error::Range));
    assert_eq!(d.groups.span(d.h.groups).err(), Some(Error::Range));
}
