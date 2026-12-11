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

//! The packer refuses a tree no reader would take, through the same rules a
//! reader checks (table_check.rs).

mod common;

use std::io::Cursor;

use common::{dir, file};
use nonos_pkg_drive::pack::{pack, Item};
use nonos_pkg_drive::Role;

fn packs(items: &[(&str, Item)]) -> Result<(), String> {
    let items: Vec<(Vec<u8>, Item)> = items.iter().map(|(p, i)| (p.as_bytes().to_vec(), i.clone())).collect();
    pack(&items, Role::Packages, "t", 1, Cursor::new(Vec::new())).map(|_| ()).map_err(|e| e.to_string())
}

#[test]
fn each_broken_rule_is_named() {
    let cases: [(&[(&str, Item)], &str); 6] = [
        (&[("b", file(b"")), ("a", file(b""))], "out of order"),
        (&[("a", file(b"")), ("a", file(b""))], "out of order"),
        (&[("a/b", file(b""))], "parent"),
        (&[("a", file(b"")), ("a/b", file(b""))], "parent"),
        (&[("a", dir()), ("a/..", file(b""))], "'..'"),
        (&[("a//b", file(b""))], "empty"),
    ];
    for (items, why) in cases {
        let e = packs(items).expect_err(why);
        assert!(e.contains(why), "{why}: {e}");
    }
    assert!(packs(&[("a", Item::Link { target: vec![] })]).unwrap_err().contains("kind"));
    assert!(packs(&[("a", dir()), ("a/b", file(b"x"))]).is_ok());
}

#[test]
fn an_empty_drive_packs_and_opens() {
    let img = common::image(&[]);
    let d = common::open(img).unwrap();
    assert!(d.table.is_empty());
    assert_eq!((d.h.data_bytes, d.h.groups), (0, 0));
}
