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

//! The children of one directory (`capsule_vfs` `store/fdtable/children.rs`):
//! the store answer behind `LIST_CHILDREN`, held to what a whole-path listing
//! shows, paged so a directory past one listing still comes back whole.

use crate::store::Store;

/// The vendor directory of a run, as cargo reads it.
pub(crate) const V: &str = "/tmp/cc/00000000000000aa.1/tool/work/rg/vendor";
const PID: u32 = 7;

/// A store whose vendor directory holds 900 children, every fifth with a
/// long name: an empty directory, a directory only implied by the file in
/// it, or a file, in turn. With them, the entries `LIST_CHILDREN` must give.
pub(crate) fn vendor() -> (Store, Vec<String>) {
    let mut s = Store::new();
    s.mkdir_all(V, 0).expect("vendor");
    let mut want = Vec::new();
    for i in 0..900 {
        let at = format!("{V}/c{i:04}{}", "x".repeat(if i % 5 == 0 { 150 } else { 12 }));
        let made = match i % 3 {
            0 => s.mkdir(&at, 0),
            1 => s.install_chunk(&format!("{at}/src/lib.rs"), 0, b"x", 0, true),
            _ => s.install_chunk(&at, 0, b"x", 0, true),
        };
        made.expect("made");
        want.push(if i % 3 == 2 { at } else { format!("{at}/") });
    }
    (s, want)
}

pub(crate) fn names(mut raw: &[u8]) -> Vec<String> {
    let mut out = Vec::new();
    while let Some((&n, rest)) = raw.split_first() {
        let (name, tail) = rest.split_at(usize::from(n).min(rest.len()));
        out.push(String::from_utf8_lossy(name).into_owned());
        raw = tail;
    }
    out
}

/// A whole-path listing cut to the children of `dir`, as the C library and
/// std make it: the first component of each name, once, marked a directory
/// when a `/` follows it.
fn reduced(listing: &[String], dir: &str) -> Vec<String> {
    let base = dir.trim_end_matches('/');
    let mut kids = std::collections::BTreeMap::new();
    for rest in listing.iter().filter_map(|n| n.strip_prefix(base)?.strip_prefix('/')) {
        let (name, below) = rest.split_once('/').map_or((rest, false), |(n, _)| (n, true));
        *kids.entry(name).or_insert(false) |= below;
    }
    kids.iter().map(|(n, d)| format!("{base}/{n}{}", if *d { "/" } else { "" })).collect()
}

#[test]
fn small_pages_stop_at_the_first_child_that_does_not_fit_and_miss_none() {
    let (s, want) = vendor();
    let (mut got, mut after) = (Vec::new(), None::<String>);
    loop {
        let page = names(&s.children(V, 700, PID, after.as_deref(), None));
        let Some(last) = page.last() else { break };
        after = last.trim_end_matches('/').rsplit('/').next().map(String::from);
        got.extend(page);
        assert!(got.len() <= want.len(), "a child came twice");
    }
    assert_eq!(got, want);
}

#[test]
fn children_show_what_a_listing_shows_and_nothing_it_leaves_out() {
    let mut s = Store::new();
    // `/docsX` only begins as `/docs` does: no child of it, by whole component.
    let stored = [
        ("/docs/a", PID),
        ("/docsX/a", PID),
        ("/linux-home/k/wallet", 0),
        ("/linux-private/9/key", 9),
    ];
    for (path, owner) in stored {
        s.install_chunk(path, 0, b"x", owner, true).expect("put");
    }
    s.install_chunk("/linux-private/7/note", 0, b"x", PID, true).expect("put");
    s.mkdir_all("/docs/empty", PID).expect("mkdir");
    // A name no u8 length carries, left out of both and nothing after it.
    s.install_chunk(&format!("/docs/{}", "n".repeat(251)), 0, b"x", PID, true).expect("put");
    s.install_chunk("/docs/z", 0, b"x", PID, true).expect("put");
    for (dir, viewer) in
        [("/", PID), ("/docs", PID), ("/linux-private", PID), ("/linux-private", 9)]
    {
        let got = names(&s.children(dir, 4096, viewer, None, None));
        assert_eq!(
            got,
            reduced(&names(&s.list(dir, 4096, viewer, None)), dir),
            "{dir} for {viewer}"
        );
    }
    let docs = names(&s.children("/docs", 4096, PID, None, None));
    assert_eq!(docs, ["/docs/a", "/docs/empty/", "/docs/z"], "no /docsX name below /docs");
    assert!(names(&s.children("/", 4096, PID, None, None)).contains(&"/docsX/".to_string()));
    assert!(!names(&s.children("/", 4096, PID, None, None))
        .iter()
        .any(|n| n.starts_with("/linux")));
    assert_eq!(names(&s.children("/linux-private", 4096, 9, None, None)), ["/linux-private/9/"]);
}
