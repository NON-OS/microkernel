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
use super::types::{File, Store};
use crate::store::owned::hidden;

impl Store {
    /// The nodes a walk that starts at `within` may count, sort, cap or
    /// show: every node when `within` is itself in a guarded tree, which the
    /// request gate admits only from a ForeignExec holder, or in an owned
    /// tree, which it admits only from that tree's owner; otherwise every
    /// node outside the guarded and owned trees (owned.rs).
    ///
    /// Every answer that covers more than the one path a request names (a
    /// listing, a search, a directory total) walks this and not `files`.
    /// The guarded nodes are then gone before any count, sort or cap is
    /// taken. Filtered afterwards, a capped search answered whether a guarded
    /// file matched (NKA-2026-015) and a root total summed the guarded trees
    /// (NKA-2026-049).
    pub(super) fn shown<'a>(&'a self, within: &str) -> impl Iterator<Item = &'a File> + 'a {
        let inside = hidden(within);
        self.files.iter().filter(move |f| inside || !hidden(&f.name))
    }

    /// The link names a walk that starts at `within` may show, by the rule
    /// of `shown`: a link in a hidden tree only to a walk that starts inside
    /// it, so a listing of /tmp or / names no run, boot word or name a
    /// child chose.
    pub(super) fn shown_links<'a>(&'a self, within: &str) -> impl Iterator<Item = &'a str> + 'a {
        let inside = hidden(within);
        self.links.keys().map(String::as_str).filter(move |name| inside || !hidden(name))
    }

    /// What follows `name` in its entry: a NUL for a link `viewer` may use
    /// when `marks` asks, with the root of the viewer, as the walk follows
    /// it for that root alone (rooted/stamp.rs). None leaves a name holding
    /// NUL out of such a listing, so no name reads as marked.
    pub(super) fn mark(
        &self,
        name: &str,
        viewer: u32,
        marks: Option<&CallerRoot>,
    ) -> Option<&'static [u8]> {
        let Some(root) = marks else { return Some(b"") };
        if name.contains('\0') {
            return None;
        }
        let own =
            self.link_at(name).is_some_and(|(_, owner, stamp)| root.may_use(stamp, owner, viewer));
        Some(if own { b"\0" } else { b"" })
    }
}

/// The entries of `kids` under `base`, up to the first that does not fit.
pub(super) fn page<K, M>(kids: &BTreeMap<K, bool>, base: &str, max_bytes: usize, mark: M) -> Vec<u8>
where
    K: Borrow<str>,
    M: Fn(&str) -> Option<&'static [u8]>,
{
    let mut out = Vec::new();
    for (name, is_dir) in kids {
        let path = [base, "/", name.borrow()].concat();
        let Some(tail) = mark(&path) else { continue };
        let mut entry = path.into_bytes();
        entry.extend_from_slice(if *is_dir { b"/" } else { tail });
        let Ok(len) = u8::try_from(entry.len()) else { continue };
        if out.len().saturating_add(1).saturating_add(entry.len()) > max_bytes {
            break;
        }
        out.push(len);
        out.extend_from_slice(&entry);
    }
    out
}
