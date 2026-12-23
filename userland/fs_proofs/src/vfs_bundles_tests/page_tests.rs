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

//! The listings of /toolchains: the top from the list alone, mounting
//! nothing; the children of a directory paged in byte order as the store
//! pages its own (store/fdtable/children.rs); every path below one.

use nonos_libc::toolchain::toolchain_reads;

use super::fixture::{bytes, dir, file, go_bundle, names, shelved, store_over};
use crate::store::Store;

/// Every child of `dir`, a page of `max` bytes at a time.
fn paged(s: &Store, dir: &str, max: usize) -> (Vec<String>, usize) {
    let (mut all, mut pages) = (Vec::new(), 0);
    loop {
        let after = all.last().map(|n: &String| {
            let name = n.trim_end_matches('/');
            name.rsplit('/').next().unwrap_or(name).to_string()
        });
        let page = names(&s.children(dir, max, 1, after.as_deref(), false));
        if page.is_empty() {
            return (all, pages);
        }
        pages += 1;
        all.extend(page);
    }
}

#[test]
fn the_top_lists_the_bundles_and_mounts_none() {
    let lua = shelved("lua", &[file("lua", b"elf")]);
    let s = store_over(vec![go_bundle(&bytes(10)), lua]);
    let asked = toolchain_reads();
    assert_eq!(
        names(&s.children("/toolchains", 4096, 1, None, false)),
        ["/toolchains/go/", "/toolchains/lua/"]
    );
    assert_eq!(names(&s.children("/toolchains", 4096, 1, Some("go"), false)), ["/toolchains/lua/"]);
    assert_eq!(
        names(&s.list("/toolchains", 4096, 1, false)),
        ["/toolchains/go/", "/toolchains/lua/"]
    );
    assert!(names(&s.list("/", 4096, 1, false)).contains(&"/toolchains/".to_string()));
    assert!(names(&s.children("/", 4096, 1, None, false)).contains(&"/toolchains/".to_string()));
    assert_eq!(toolchain_reads(), asked, "no table read for a listing of the top");
}

#[test]
fn children_page_in_byte_order_and_each_once() {
    let names_owned: Vec<String> = (0..300).map(|i| format!("lib/m{i:03}.rs")).collect();
    let mut items =
        vec![dir("lib"), dir("lib/core"), file("lib/core/x", b"x"), file("lib-x", b"y")];
    items.extend(names_owned.iter().map(|n| file(n, b"z")));
    let s = store_over(vec![shelved("rust", &items)]);
    let (all, pages) = paged(&s, "/toolchains/rust/lib", 512);
    assert!(pages > 5, "{pages} pages");
    assert_eq!(all.len(), 301);
    assert_eq!(all[0], "/toolchains/rust/lib/core/");
    assert_eq!(all[1], "/toolchains/rust/lib/m000.rs");
    let mut sorted = all.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted, all, "byte order, none twice");
    let (root, _) = paged(&s, "/toolchains/rust", 40);
    assert_eq!(root, ["/toolchains/rust/lib/", "/toolchains/rust/lib-x"]);
}

#[test]
fn a_page_stops_at_the_first_child_that_does_not_fit() {
    let s = store_over(vec![go_bundle(&bytes(10))]);
    let first = names(&s.children("/toolchains/go", 22, 1, None, false));
    assert_eq!(first, ["/toolchains/go/bin/"]);
    assert!(s.children("/toolchains/go", 10, 1, None, false).is_empty());
}

#[test]
fn a_whole_listing_names_every_path_below_once() {
    let s = store_over(vec![go_bundle(&bytes(10))]);
    let all = names(&s.list("/toolchains/go", 4096, 1, false));
    let want = [
        "/toolchains/go/bin/",
        "/toolchains/go/bin/go",
        "/toolchains/go/pkg/",
        "/toolchains/go/pkg/runtime.a",
        "/toolchains/go/src/",
        "/toolchains/go/src/fmt.go",
    ];
    assert_eq!(all, want);
    assert_eq!(names(&s.list("/toolchains/go/bin/", 4096, 1, false)), ["/toolchains/go/bin/go"]);
}

#[test]
fn no_bundle_listed_shows_no_toolchains() {
    let s = store_over(Vec::new());
    assert!(!names(&s.list("/", 4096, 1, false)).contains(&"/toolchains/".to_string()));
    assert!(!names(&s.children("/", 4096, 1, None, false)).contains(&"/toolchains/".to_string()));
    assert!(s.children("/toolchains", 4096, 1, None, false).is_empty());
}
