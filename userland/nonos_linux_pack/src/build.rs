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

//! Writing a pack: the one layout `Pack::parse` accepts, from the files of
//! a package the installer has verified. A source it could not write so
//! that the parser takes it back is refused here, before anything lands.

use alloc::vec::Vec;

use crate::format::{pages, up, DATA_ALIGN, DIGEST_LEN, ENTRY_LEN, HEADER_LEN};
use crate::format::{
    MAX_ENTRIES, MAX_PACK, PIECE_LEN, TARGET_MAX, VERSION, VERSION_V1, VERSION_V3,
};
use crate::kind::Kind;
use crate::piece::Piece;
use crate::refused::Refused;

/// One file, directory or link of a package: its path under the package
/// root, and its bytes, or the target of a link, borrowed: a package is not
/// copied once more to be packed.
pub struct Source<'a> {
    pub name: Vec<u8>,
    pub kind: Kind,
    pub exec: bool,
    pub bytes: &'a [u8],
    /// Which piece of a larger file `bytes` are, for a file only.
    pub piece: Option<Piece>,
}

/// A pack in version 3 when it holds a piece, else in version 2, so a pack
/// with no piece is the bytes it was before pieces were.
pub fn build(sources: Vec<Source>) -> Result<Vec<u8>, Refused> {
    let version = match sources.iter().any(|s| s.piece.is_some()) {
        true => VERSION_V3,
        false => VERSION,
    };
    build_version(sources, version)
}

/// A pack in `version`, 1 to 3: version 1 is what devices installed before
/// version 2 hold, and is still read. Only version 3 holds pieces, and it
/// holds at least one.
pub fn build_version(mut sources: Vec<Source>, version: u16) -> Result<Vec<u8>, Refused> {
    let piece_count = sources.iter().filter(|s| s.piece.is_some()).count();
    let pieced = version == VERSION_V3;
    if ![VERSION_V1, VERSION, VERSION_V3].contains(&version)
        || pieced != (piece_count > 0)
        || piece_count > usize::from(u16::MAX)
    {
        return Err(Refused::Build);
    }
    let paged = version != VERSION_V1;
    sources.sort_by(|a, b| a.name.cmp(&b.name));
    let ok = |s: &Source| match s.kind {
        Kind::Dir => s.bytes.is_empty(),
        Kind::Link => (1..=TARGET_MAX).contains(&s.bytes.len()) && !s.bytes.contains(&0),
        Kind::File => s.piece.is_none_or(|p| p.holds(s.bytes.len() as u64)),
    };
    let whole = |s: &Source| s.kind == Kind::File || s.piece.is_none();
    let fits = sources.len() <= MAX_ENTRIES
        && sources.iter().all(|s| crate::name::valid(&s.name) && ok(s) && whole(s))
        && sources.windows(2).all(|w| w[0].name < w[1].name);
    if !fits {
        return Err(Refused::Build);
    }
    let names_off = HEADER_LEN + sources.len() * ENTRY_LEN;
    let names_len: usize = sources.iter().map(|s| s.name.len()).sum();
    let page_count: usize = match paged {
        true => sources.iter().filter(|s| s.kind == Kind::File).map(|s| pages(s.bytes.len())).sum(),
        false => 0,
    };
    let pages_len = page_count * DIGEST_LEN;
    let pieces_len = piece_count * PIECE_LEN;
    let data_off =
        up(names_off + names_len + pages_len + pieces_len, DATA_ALIGN).ok_or(Refused::Build)?;
    let mut at = Vec::with_capacity(sources.len());
    let mut end = data_off;
    for s in &sources {
        let align = crate::format::align(paged && s.kind == Kind::File, s.bytes.len());
        let start = match s.kind {
            Kind::Dir => 0,
            _ if s.bytes.is_empty() => data_off,
            _ => up(end, align).ok_or(Refused::Build)?,
        };
        end = end.max(start + s.bytes.len());
        at.push(start);
    }
    if end > MAX_PACK {
        return Err(Refused::Build);
    }
    let layout = crate::write::Layout {
        version,
        names: (names_off, names_len),
        pages_len,
        pieces: piece_count,
        data: data_off,
        end,
    };
    crate::write::write(&sources, &at, layout)
}
