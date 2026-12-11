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

//! Only a listing id that is a safe file name becomes a file of the tree,
//! and only such files are read back, each once, at most sixteen.

use crate::local_keep::{listing_ids, listing_path, PREFIX};

#[test]
fn a_safe_id_is_a_file_of_the_tree() {
    let path = listing_path("community.hello-2").expect("safe");
    assert_eq!(path, "/nonos/marketplace/local/community.hello-2.bin");
    assert!(path.starts_with(PREFIX));
}

#[test]
fn an_id_that_is_not_a_safe_file_name_is_refused() {
    let refused = [
        "",
        "community.",
        "community.a.b",
        "community.../x",
        "community.a/b",
        "community.Hello",
        "community.a_b",
        "community.a b",
        "org.hello",
        "hello",
        "Community.hello",
    ];
    for id in refused {
        assert_eq!(listing_path(id), None, "{id}");
    }
    let long = ["community.", &"a".repeat(200)].concat();
    assert_eq!(listing_path(&long), None);
}

#[test]
fn only_listing_files_are_read_back_once_each() {
    let paths: Vec<String> = [
        "/nonos/marketplace/local/community.b.bin",
        "/nonos/marketplace/local/community.a.bin",
        "/nonos/marketplace/local/community.a.bin",
        "/nonos/marketplace/local/trusted.keys",
        "/nonos/marketplace/local/sub/community.c.bin",
        "/nonos/marketplace/local/community.D.bin",
        "/nonos/marketplace/local/community.e.bin.old",
        "/nonos/marketplace/index.bin",
    ]
    .map(String::from)
    .to_vec();
    assert_eq!(listing_ids(&paths), ["community.a", "community.b"]);
}

#[test]
fn at_most_sixteen_listing_files_are_read_back() {
    let paths: Vec<String> = (0..40).map(|n| format!("{PREFIX}community.app-{n:02}.bin")).collect();
    let ids = listing_ids(&paths);
    assert_eq!(ids.len(), 16);
    assert_eq!(ids.first(), Some(&"community.app-00"));
}
