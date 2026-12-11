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

//! Serving a guest-visible path out of the packs: whether it is there, and
//! its bytes. A path the packs do not hold is None, and
//! the tree of the store answers it instead. A file is served from the
//! first pack that holds it, and when that is a piece of a larger file,
//! from every pack that holds a piece of it (pieces.rs).

use alloc::vec::Vec;
use core::ops::Range;

use nonos_linux_pack::{Entry, Kind};

use super::table::{with, Loaded};
use super::{page_read, pieces};

/// A visible path as a pack names it: no leading `/`.
pub(super) fn name(visible: &[u8]) -> &[u8] {
    visible.strip_prefix(b"/").unwrap_or(visible)
}

/// The first pack holding the file `n`, and its entry there.
fn file(packs: &[Loaded], n: &[u8]) -> Option<(usize, Entry<'static>)> {
    packs
        .iter()
        .enumerate()
        .find_map(|(i, p)| p.index.find(n).filter(|e| e.kind == Kind::File).map(|e| (i, e)))
}

/// Its size and whether it is a directory: one a pack names, or one with a
/// pack files below it; a name no pack has is known at once (names.rs).
/// A piece answers for its whole.
pub fn stat(visible: &[u8]) -> Option<(u64, bool)> {
    let n = name(visible);
    with(|packs| {
        let looked = (!super::names::absent(packs, n)).then_some(packs.iter()).into_iter();
        looked.flatten().find_map(|p| match p.index.find(n) {
            Some(e) => {
                Some((e.piece.map_or(e.data.len() as u64, |p| p.whole), e.kind == Kind::Dir))
            }
            None if !n.is_empty() && !p.index.under(n).is_empty() => Some((0, true)),
            None => None,
        })
    })
}

/// Its bytes, up to `max`, served only once they are its digest.
pub fn read(visible: &[u8], max: u32) -> Option<Result<Vec<u8>, &'static str>> {
    let n = name(visible);
    with(|packs| {
        let (i, e) = file(packs, n)?;
        if e.piece.is_some() {
            return Some(pieces::of(packs, n).and_then(|parts| pieces::read(packs, &parts, max)));
        }
        Some(page_read::whole(&mut packs[i], &e).map(|mut bytes| {
            bytes.truncate(max as usize);
            bytes
        }))
    })
}

/// A file a version 2 or 3 pack holds with page digests: its size and its
/// whole digest, which names it to `read_pages` for as long as it is open.
pub fn paged(visible: &[u8]) -> Option<(u64, [u8; 16])> {
    let n = name(visible);
    with(|packs| {
        let (i, e) = file(packs, n)?;
        match e.piece {
            Some(p) => Some((p.whole, p.id)),
            None => (packs[i].index.paged() && !e.pages.is_empty())
                .then(|| (e.data.len() as u64, e.digest)),
        }
    })
}

/// Pages `pages` of the file `paged` named, each served only once it is
/// its digest. Err when the packs hold another file under that name now,
/// or a page is not its digest.
pub fn read_pages(
    visible: &[u8],
    digest: &[u8; 16],
    pages: Range<usize>,
) -> Result<Vec<Vec<u8>>, &'static str> {
    let n = name(visible);
    with(|packs| {
        let (i, e) = file(packs, n).ok_or("the packed file is gone")?;
        match e.piece {
            Some(p) if p.id == *digest => {
                let parts = pieces::of(packs, n)?;
                pieces::pages(packs, &parts, pages)
            }
            None if e.digest == *digest => page_read::pages(&mut packs[i], &e, pages),
            _ => Err("the packed file changed"),
        }
    })
}
