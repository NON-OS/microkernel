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

//! The bytes of one packed file read out of its pack: whole, or a run of its
//! pages in one window, each served only once it is its digest.

use alloc::vec::Vec;
use core::ops::Range;

use nonos_linux_pack::Entry;

use super::table::Loaded;

/// The file `e` of `p`, read whole and served only once it is its digest.
pub fn whole(p: &mut Loaded, e: &Entry<'static>) -> Result<Vec<u8>, &'static str> {
    let len = u32::try_from(e.data.len()).map_err(|_| "too large")?;
    let bytes = p.stream.read_window(e.data.start as u64, len)?;
    match p.index.verify(e, &bytes).is_ok() {
        true => Ok(bytes),
        false => Err("a packed file is not its digest"),
    }
}

/// Pages `pages` of the file `e` of `p`, read in one window and each
/// served only once it is its digest.
pub fn pages(
    p: &mut Loaded,
    e: &Entry<'static>,
    pages: Range<usize>,
) -> Result<Vec<Vec<u8>>, &'static str> {
    if pages.end > e.pages.len() || pages.is_empty() {
        return Err("no such page");
    }
    let first = p.index.page_bytes(e, pages.start).ok_or("no such page")?;
    let last = p.index.page_bytes(e, pages.end - 1).ok_or("no such page")?;
    let len = u32::try_from(last.end - first.start).map_err(|_| "too large")?;
    let window = p.stream.read_window(first.start as u64, len)?;
    let mut out = Vec::with_capacity(pages.len());
    for page in pages {
        let at = p.index.page_bytes(e, page).ok_or("no such page")?;
        let bytes = window.get(at.start - first.start..at.end - first.start).ok_or("a cut read")?;
        let ok =
            p.index.verify_page(e, page, bytes).map_err(|_| "a packed page is not its digest")?;
        out.push(ok.to_vec());
    }
    crate::linux::start_say::clock::read(window.len());
    Ok(out)
}
