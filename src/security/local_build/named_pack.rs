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

//! The images the named start of a tool image takes (ADR 0006, C1 of the
//! go run page), one pack to a tool tree: a caller finds a name in the pack
//! of its own tree and in no other. A pack the rule could read two ways
//! (two packs of one tree, or one name twice in a pack) is refused whole,
//! ENOENT, and `sound` holds every pack of the kernel to that. Pure.

use super::named_word::NAME_MAX;
use super::tool_trees::ToolTree;

/// One image the kernel carries, by the name a tool starts it by.
#[derive(Debug, PartialEq, Eq)]
pub struct Image {
    pub name: &'static str,
    pub bytes: &'static [u8],
}

/// The images of one tool tree: only a caller of that tree finds them.
pub struct Pack {
    pub tree: &'static ToolTree,
    pub images: &'static [Image],
}

/// The packs of this kernel: the pack of go-test on a development kernel
/// built with it (named_go.rs, condition C7 of the go run page), and none
/// on any other kernel.
#[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-go-test"))]
pub const PACKS: &[Pack] = &[super::named_go::PACK];
#[cfg(not(all(feature = "nonos-dev-attest", feature = "nonos-capsule-go-test")))]
pub const PACKS: &[Pack] = &[];

/// Whether every name of every pack is 1 to `NAME_MAX` bytes, so the bound
/// of the form word refuses no name a pack carries; no tree has two packs;
/// and no pack names one image twice.
pub fn sound(packs: &[Pack]) -> bool {
    let fits = |i: &Image| !i.name.is_empty() && i.name.len() <= NAME_MAX as usize;
    let once =
        |p: &Pack| p.images.iter().all(|i| one(p.images.iter().filter(|j| j.name == i.name)));
    let lone = |p: &Pack| one(packs.iter().filter(|q| q.tree == p.tree));
    packs.iter().all(|p| p.images.iter().all(fits) && once(p) && lone(p))
}

/// The image `name` in the pack of `tree`, and in no other pack; none when
/// the tree has no pack, or the name or the pack could be read two ways.
pub fn image_in<'p>(packs: &'p [Pack], tree: &ToolTree, name: &[u8]) -> Option<&'p Image> {
    let pack = lone(packs.iter().filter(|p| p.tree == tree))?;
    lone(pack.images.iter().filter(|i| i.name.as_bytes() == name))
}

/// The one item of `it`, or none for no item or more than one.
fn lone<T>(mut it: impl Iterator<Item = T>) -> Option<T> {
    let first = it.next()?;
    it.next().is_none().then_some(first)
}

/// Whether `it` holds exactly one item.
fn one<T>(it: impl Iterator<Item = T>) -> bool {
    lone(it).is_some()
}
