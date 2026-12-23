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

use alloc::vec::Vec;

use super::caller_root::CallerRoot;
use super::dirstat::in_subtree;
use super::types::{Store, StoreError};

/// Where the Linux personality keeps the private directories of each family.
pub(super) const PRIVATE: &str = "/linux-private";

impl Store {
    pub fn stat(&self, path: &str) -> Result<(u64, bool, u64, u16), StoreError> {
        if let Some(rel) = crate::pkg::rel(path) {
            return self.pkg.stat(rel);
        }
        if crate::store::toolchains::under(path) {
            return self.bundles.stat(path);
        }
        match self.find(path) {
            Some(i) => {
                let f = &self.files[i];
                // A directory reports its immediate child count in place of a
                // byte size, so a listing can show how full each folder is.
                let size = if f.is_dir { self.child_count(path) } else { self.size_of(i) };
                Ok((size, f.is_dir, f.mtime, f.mode))
            }
            None => Err(StoreError::NotFound),
        }
    }

    // Number of entries directly under `path` (one level deep).
    fn child_count(&self, path: &str) -> u64 {
        let mut prefix = alloc::string::String::from(path);
        prefix.push('/');
        self.files
            .iter()
            .filter(|f| {
                f.name.strip_prefix(prefix.as_str()).is_some_and(|rest| !rest.contains('/'))
            })
            .count() as u64
    }

    /// Every path below the directory `prefix` names, by whole component
    /// (dirstat.rs `in_subtree`), that `viewer` may see, from what `shown`
    /// leaves, so a guarded name never spends the budget. A Linux family
    /// scratch directories are its own: listed to the process that made
    /// them, and to no file manager, editor or other capsule. With `marks`,
    /// the LIST_LINKS form: each entry ends as `mark` ends it.
    pub fn list(
        &self,
        prefix: &str,
        max_bytes: usize,
        viewer: u32,
        marks: Option<&CallerRoot>,
    ) -> Vec<u8> {
        if let Some(rel) = crate::pkg::rel(prefix.trim_end_matches('/')) {
            return self.pkg.list(rel, max_bytes);
        }
        if crate::store::toolchains::under(prefix) {
            return self.bundles.list(prefix.trim_end_matches('/'), max_bytes);
        }
        let mut out = self.pkg_entry(prefix, max_bytes);
        for f in self.shown(prefix) {
            let private = f.name.starts_with(PRIVATE) && f.owner != viewer;
            let left_out = private || self.mark(&f.name, viewer, marks).is_none();
            if !in_subtree(&f.name, prefix) || left_out {
                continue;
            }
            let mut nb = Vec::from(f.name.as_bytes());
            if f.is_dir {
                nb.push(b'/');
            }
            if nb.len() > 255 || out.len() + 1 + nb.len() > max_bytes {
                continue;
            }
            out.push(nb.len() as u8);
            out.extend_from_slice(&nb);
        }
        // A link is listed as a name, never as a directory (links.rs).
        for name in self.shown_links(prefix).filter(|name| in_subtree(name, prefix)) {
            let Some(tail) = self.mark(name, viewer, marks) else { continue };
            let entry = [name.as_bytes(), tail].concat();
            let Ok(len) = u8::try_from(entry.len()) else { continue };
            if out.len().saturating_add(1).saturating_add(entry.len()) <= max_bytes {
                out.push(len);
                out.extend_from_slice(&entry);
            }
        }
        out
    }

    /// "/pkg/" and "/toolchains/" themselves, in a listing of a directory
    /// they are in, once each is there; their paths only in their own.
    fn pkg_entry(&self, prefix: &str, max_bytes: usize) -> Vec<u8> {
        let mut out = Vec::new();
        let pkg: (&str, &[u8], &dyn Fn() -> bool) = ("/pkg", b"/pkg/", &|| self.pkg.present());
        let bundles: (&str, &[u8], &dyn Fn() -> bool) =
            ("/toolchains", b"/toolchains/", &|| self.bundles.present());
        for (root, name, there) in [pkg, bundles] {
            let Ok(len) = u8::try_from(name.len()) else { continue };
            let fits = out.len().saturating_add(1).saturating_add(name.len()) <= max_bytes;
            // Asked last: whether each is there may ask a device.
            if in_subtree(root, prefix) && fits && there() {
                out.push(len);
                out.extend_from_slice(name);
            }
        }
        out
    }
}
