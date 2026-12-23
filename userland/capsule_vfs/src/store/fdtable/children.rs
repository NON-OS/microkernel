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

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use core::borrow::Borrow;

use super::caller_root::CallerRoot;
use super::query::PRIVATE;
use super::shown::page;
use super::types::Store;

impl Store {
    /// The children of the directory `dir` that `viewer` may see, from what
    /// `shown` leaves, as `list` would show them, one entry each in byte
    /// order: `<dir>/<name>`, and a `/` after a directory, stored or only
    /// implied by a name below it. Only names after `after` are given.
    ///
    /// A whole-path listing of a large tree passes `MAX_LIST_BYTES` and drops
    /// children with no error, and a prefix cannot narrow it, as LIST takes
    /// a directory. So this stops at the first entry that does not fit,
    /// never skipping it, and the caller asks again after the last it got.
    /// A directory of the package drive pages the same, as its listing is
    /// cut the same way. A name over 255 bytes is never listed, by either.
    /// With `marks`, the LIST_LINKS form (shown.rs `mark`).
    pub fn children(
        &self,
        dir: &str,
        max_bytes: usize,
        viewer: u32,
        after: Option<&str>,
        marks: Option<&CallerRoot>,
    ) -> Vec<u8> {
        let base = dir.trim_end_matches('/');
        let mark = |name: &str| self.mark(name, viewer, marks);
        if let Some(rel) = crate::pkg::rel(base) {
            let mut kids: BTreeMap<String, bool> = BTreeMap::new();
            self.pkg.each_below(rel, |rest, is_dir| add(&mut kids, rest, is_dir, after));
            return page(&kids, base, max_bytes, mark);
        }
        if crate::store::toolchains::under(base) {
            return self.bundles.children(base, max_bytes, after);
        }
        let mut kids: BTreeMap<&str, bool> = BTreeMap::new();
        if base.is_empty() && self.pkg.present() {
            add(&mut kids, "pkg", true, after);
        }
        if base.is_empty() && self.bundles.present() {
            add(&mut kids, "toolchains", true, after);
        }
        for f in self.shown(dir) {
            let Some(rest) = f.name.strip_prefix(base).and_then(|r| r.strip_prefix('/')) else {
                continue;
            };
            if f.name.starts_with(PRIVATE) && f.owner != viewer {
                continue;
            }
            add(&mut kids, rest, f.is_dir, after);
        }
        for name in self.shown_links(dir) {
            if let Some(rest) = name.strip_prefix(base).and_then(|r| r.strip_prefix('/')) {
                add(&mut kids, rest, false, after);
            }
        }
        page(&kids, base, max_bytes, mark)
    }
}

/// Keeps the child that `rest`, a path below the directory, is in, marked
/// a directory when a name follows it or it is one. A child at or before
/// `after` is never kept, so a page costs no time or memory for the
/// children the pages before it gave.
fn add<'a, K>(kids: &mut BTreeMap<K, bool>, rest: &'a str, is_dir: bool, after: Option<&str>)
where
    K: Ord + Borrow<str> + From<&'a str>,
{
    let (name, below) = rest.split_once('/').map_or((rest, false), |(n, _)| (n, true));
    if after.is_some_and(|a| name <= a) {
        return;
    }
    match kids.get_mut(name) {
        Some(d) => *d |= below || is_dir,
        None => {
            kids.insert(K::from(name), below || is_dir);
        }
    }
}
