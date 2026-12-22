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

//! Listings of `/toolchains`, in the forms of Store::list and
//! Store::children. The top lists the names the kernel gave and mounts
//! nothing; a directory of a bundle mounts that bundle alone.

use alloc::vec::Vec;

use super::shelf::{Shelf, Slot, State};
use super::spot::{spot, Spot};
use super::tree::Node;
use super::walk::{first_at, merged, put_entry, Kids};
use crate::store::toolchains::TOOLCHAINS;

impl Shelf {
    /// The children of the directory `dir` after `after`, `<dir>/<name>`
    /// and a `/` after a directory, up to the first that does not fit.
    pub fn children(&self, dir: &str, max_bytes: usize, after: Option<&str>) -> Vec<u8> {
        let mut out = Vec::new();
        let mut st = self.state.borrow_mut();
        let mut put =
            |name: &str, is_dir: bool| put_entry(&mut out, max_bytes, &[dir, "/", name], is_dir);
        match spot(dir) {
            Ok(Spot::Top) => {
                let mut names = shown(&mut st);
                names.sort_unstable();
                for name in names.into_iter().filter(|n| after.map_or(true, |a| *n > a)) {
                    if !put(name, true) {
                        break;
                    }
                }
            }
            Ok(Spot::In(name, inside)) => {
                let Ok((i, Node::Dir)) = st.node(&name, inside) else { return out };
                let Ok(trees) = st.trees(i) else { return out };
                let mut walks: Vec<Kids<'_>> =
                    trees.into_iter().map(|(_, t)| Kids::new(t, inside, after)).collect();
                merged(&mut walks, put);
            }
            Err(_) => {}
        }
        out
    }

    /// Every path below the directory `dir`, each once, a directory with a
    /// `/` after, up to the first that does not fit. The top lists only
    /// the bundles, so no listing hashes a bundle no one opened.
    pub fn list(&self, dir: &str, max_bytes: usize) -> Vec<u8> {
        let mut out = Vec::new();
        let mut st = self.state.borrow_mut();
        match spot(dir) {
            Ok(Spot::Top) => {
                for name in shown(&mut st) {
                    if !put_entry(&mut out, max_bytes, &[TOOLCHAINS, "/", name], true) {
                        break;
                    }
                }
            }
            Ok(Spot::In(name, inside)) => below(&mut st, &mut out, max_bytes, (&name, inside)),
            Err(_) => {}
        }
        out
    }
}

/// The names of the bundles listed and not refused, so a listing shows
/// none that every lookup would answer with EIO.
fn shown(st: &mut State) -> Vec<&str> {
    if st.listed().is_err() {
        return Vec::new();
    }
    let all = st.listing.as_deref().unwrap_or(&[]).iter().zip(&st.slots);
    all.filter(|(_, s)| !matches!(s, Slot::Refused)).map(|(l, _)| l.name.as_str()).collect()
}

/// The paths below `inside` of the bundle `name`, its own first, then
/// those of each part that no tree before it holds.
fn below(
    st: &mut State,
    out: &mut Vec<u8>,
    max_bytes: usize,
    (name, inside): (&nonos_toolchain_bundle::Name, &str),
) {
    let Ok((i, Node::Dir)) = st.node(name, inside) else { return };
    let Ok(trees) = st.trees(i) else { return };
    let prefix =
        if inside.is_empty() { alloc::string::String::new() } else { [inside, "/"].concat() };
    let root = [TOOLCHAINS, "/", name.as_str(), "/"].concat();
    for (k, (_, index)) in trees.iter().enumerate() {
        let mut at = first_at(index, &prefix);
        while let Some(e) = index.get(at).filter(|e| e.path.starts_with(prefix.as_str())) {
            at = at.saturating_add(1);
            let earlier =
                trees.get(..k).unwrap_or(&[]).iter().any(|(_, t)| t.find(e.path).is_some());
            if e.kind == nonos_toolchain_bundle::Kind::Part || earlier {
                continue;
            }
            let is_dir = e.kind == nonos_toolchain_bundle::Kind::Directory;
            if !put_entry(out, max_bytes, &[root.as_str(), e.path], is_dir) {
                return;
            }
        }
    }
}
