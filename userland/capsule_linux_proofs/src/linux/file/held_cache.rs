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

//! The name rules of the family's file copies (held/cache/names.rs), mounted
//! as shipped over a stand-in copy table with the fields they read: a copy
//! follows its name, and a renamed directory takes the copies under it.
//! `hold` and `held` stand for the opens and reads that fill and show the
//! table; each copy holds the path it was made at as its bytes.

mod table {
    use alloc::vec::Vec;
    use core::cell::RefCell;

    pub(super) struct Entry {
        pub(super) path: Vec<u8>,
        pub(super) data: Vec<u8>,
        pub(super) stored: u64,
        pub(super) in_store: bool,
    }

    pub(super) struct Cache(pub(super) RefCell<Vec<Entry>>);

    // SAFETY: the tests run their checks of the table from one test alone.
    unsafe impl Sync for Cache {}

    pub(super) static CACHE: Cache = Cache(RefCell::new(Vec::new()));
}

#[path = "../../../../capsule_linux/src/linux/file/held/cache/names.rs"]
pub mod names;

/// The table holding one copy of each of `paths`, its bytes its own path.
pub fn hold(paths: &[&[u8]]) {
    let mut all = table::CACHE.0.borrow_mut();
    all.clear();
    all.extend(paths.iter().map(|p| table::Entry {
        path: p.to_vec(),
        data: p.to_vec(),
        stored: 0,
        in_store: false,
    }));
}

/// Each copy as the path it was made at and the path it is at now, sorted.
pub fn held() -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut out: Vec<_> =
        table::CACHE.0.borrow().iter().map(|e| (e.data.clone(), e.path.clone())).collect();
    out.sort();
    out
}

#[cfg(test)]
mod tests {
    use super::names::renamed;
    use super::{held, hold};

    fn pairs(want: &[(&str, &str)]) -> Vec<(Vec<u8>, Vec<u8>)> {
        want.iter().map(|(a, b)| (a.as_bytes().to_vec(), b.as_bytes().to_vec())).collect()
    }

    #[test]
    fn the_copy_table() {
        hold(&[b"/srv/d", b"/srv/d/f", b"/srv/d/sub/g", b"/srv/dx", b"/srv/e"]);
        renamed(b"/srv/d", b"/srv/e");
        let want = [
            ("/srv/d", "/srv/e"),
            ("/srv/d/f", "/srv/e/f"),
            ("/srv/d/sub/g", "/srv/e/sub/g"),
            ("/srv/dx", "/srv/dx"),
        ];
        assert_eq!(
            held(),
            pairs(&want),
            "the copies under a renamed directory follow it; a sibling stays"
        );
        hold(&[b"/a", b"/b"]);
        renamed(b"/a", b"/b");
        assert_eq!(held(), pairs(&[("/a", "/b")]), "a file renamed onto another replaces it");
        hold(&[]);
    }
}
