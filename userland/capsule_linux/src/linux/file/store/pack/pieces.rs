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

//! A file the packs hold in pieces (nonos_linux_pack version 3), larger
//! than one pack: its pieces found across the packs of the family and held to
//! one whole before any of it is served, then read piece by piece, each
//! piece through the digests of its own entry.

use alloc::vec::Vec;
use core::ops::Range;

use nonos_linux_pack::{whole, Entry, Piece};

use super::page_read;
use super::piece_pages::split;
use super::table::Loaded;

/// One piece: the pack it is in, its entry there and its record.
pub struct Part {
    pub pack: usize,
    pub entry: Entry<'static>,
    pub piece: Piece,
}

/// The pieces of the file `n`, in order, once they make one whole; Err
/// when they do not, so none of it is served.
pub fn of(packs: &[Loaded], n: &[u8]) -> Result<Vec<Part>, &'static str> {
    let mut found = Vec::new();
    for (pack, p) in packs.iter().enumerate() {
        let Some(entry) = p.index.find(n) else { continue };
        if let Some(piece) = entry.piece {
            found.push(Part { pack, entry, piece });
        }
    }
    let lens: Vec<(Piece, u64)> =
        found.iter().map(|f| (f.piece, f.entry.data.len() as u64)).collect();
    let order = whole(&lens).ok_or("a piece of the file is missing or not its own")?;
    let mut by: Vec<Option<Part>> = found.into_iter().map(Some).collect();
    Ok(order.into_iter().filter_map(|i| by[i].take()).collect())
}

/// Up to `max` bytes from the start of the whole, each piece read whole and
/// checked; a whole read to its end is checked against its own digest too
/// (piece_join.rs). Why it did not read is said on the log, with its size.
pub fn read(packs: &mut [Loaded], parts: &[Part], max: u32) -> Result<Vec<u8>, &'static str> {
    let first = parts.first().ok_or("a file in pieces with none")?.piece;
    let ats: Vec<u64> = parts.iter().map(|p| p.piece.at).collect();
    let read = |i: usize| page_read::whole(&mut packs[parts[i].pack], &parts[i].entry);
    let joined = super::piece_join::join(&ats, first.whole, u64::from(max), &first.id, read);
    if let Err(why) = joined {
        let name = alloc::string::String::from_utf8_lossy(parts[0].entry.name);
        let line =
            alloc::format!("[LINUX] {name}: {} bytes in pieces did not read: {why}\n", first.whole);
        let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
    }
    joined
}

/// Pages `pages` of the whole, each read from the piece that holds it.
pub fn pages(
    packs: &mut [Loaded],
    parts: &[Part],
    pages: Range<usize>,
) -> Result<Vec<Vec<u8>>, &'static str> {
    let held: Vec<(usize, usize)> =
        parts.iter().map(|p| (p.piece.first_page(), p.entry.pages.len())).collect();
    let mut out = Vec::with_capacity(pages.len());
    for (i, local) in split(&held, pages).ok_or("no such page")? {
        let part = &parts[i];
        out.extend(page_read::pages(&mut packs[part.pack], &part.entry, local)?);
    }
    Ok(out)
}
