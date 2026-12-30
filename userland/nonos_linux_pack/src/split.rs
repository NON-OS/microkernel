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

//! A package too large for one pack, laid down as several: its files put
//! into parts in name order, each part at most one pack by a bound that
//! holds whatever the layout, and a file too large for a pack of its own
//! cut into pieces at a fixed size (piece.rs), each in a part of its own.
//! A piece the image already cut (tools/nonos_linux_pack image_pieces.py,
//! sized so it alone makes a pack) is a part of its own as it came: the
//! build of that part says whether it fits.
//! Every source borrows the package's bytes: nothing of it is copied here.

use alloc::vec::Vec;

use crate::build::Source;
use crate::format::{pages, DATA_ALIGN, DIGEST_LEN, ENTRY_LEN, FILE_ALIGN, HEADER_LEN};
use crate::format::{MAX_PACK, MAX_WHOLE, PAGE, PIECE_LEN};
use crate::kind::Kind;
use crate::piece::Piece;
use crate::refused::Refused;

/// The most parts one package is laid down in.
pub const MAX_PARTS: usize = 256;

/// The most a source adds to a pack, head and data, its padding at worst.
fn cost(s: &Source, piece: bool) -> usize {
    let file = s.kind == Kind::File;
    let digests = if file { pages(s.bytes.len()) * DIGEST_LEN } else { 0 };
    let pad = match file && s.bytes.len() >= PAGE {
        true => PAGE - 1,
        false => FILE_ALIGN - 1,
    };
    let piece = if piece { PIECE_LEN } else { 0 };
    ENTRY_LEN + s.name.len() + digests + piece + s.bytes.len() + pad
}

/// The bound on a pack of sources that together cost `costs`.
fn bound(costs: usize) -> usize {
    HEADER_LEN + DATA_ALIGN - 1 + costs
}

/// The longest piece, in whole pages, of a file named `name_len` bytes long
/// that a part holding it alone takes within one pack.
pub fn piece_room(name_len: usize) -> usize {
    let fixed = bound(ENTRY_LEN + name_len + PIECE_LEN + PAGE - 1);
    let mut n = MAX_PACK.saturating_sub(fixed) / (PAGE + DIGEST_LEN) * PAGE;
    while n > 0 && fixed + n + pages(n) * DIGEST_LEN > MAX_PACK {
        n -= PAGE;
    }
    n
}

/// The parts of a package, each to be built as one pack; one part when it
/// fits one pack and holds no piece, as it was before parts. `id` gives the
/// first bytes of the BLAKE3 of a whole file, which each of its pieces
/// names it by. Refused when a file is past what pieces reach, or it takes
/// more than MAX_PARTS parts.
pub fn split<'a>(
    sources: Vec<Source<'a>>,
    id: impl Fn(&[u8]) -> [u8; DIGEST_LEN],
) -> Result<Vec<Vec<Source<'a>>>, Refused> {
    let mut sources = sources;
    sources.sort_by(|a, b| a.name.cmp(&b.name));
    // The pieces of a file share its name, which a pack holds once.
    let pieced = sources.iter().any(|s| s.piece.is_some());
    let total: usize = sources.iter().map(|s| cost(s, false)).sum();
    if bound(total) <= MAX_PACK && !pieced {
        return Ok(alloc::vec![sources]);
    }
    let mut parts: Vec<Vec<Source<'a>>> = Vec::new();
    let (mut open, mut used): (Vec<Source<'a>>, usize) = (Vec::new(), 0);
    for s in sources {
        if s.piece.is_some() {
            parts.push(alloc::vec![s]);
            continue;
        }
        if bound(cost(&s, false)) > MAX_PACK && s.kind == Kind::File {
            // Too large for a part of its own: each piece is one part.
            for p in pieces(&s, &id)? {
                parts.push(alloc::vec![p]);
            }
            continue;
        }
        let c = cost(&s, false);
        if !open.is_empty() && bound(used + c) > MAX_PACK {
            parts.push(core::mem::take(&mut open));
            used = 0;
        }
        used += c;
        open.push(s);
    }
    if !open.is_empty() {
        parts.push(open);
    }
    match parts.len() <= MAX_PARTS {
        true => Ok(parts),
        false => Err(Refused::Build),
    }
}

/// The pieces of the file `s`, each of the fixed size its name allows but
/// the last, which ends it.
fn pieces<'a>(
    s: &Source<'a>,
    id: &impl Fn(&[u8]) -> [u8; DIGEST_LEN],
) -> Result<Vec<Source<'a>>, Refused> {
    let (bytes, room) = (s.bytes, piece_room(s.name.len()));
    let count = bytes.len().div_ceil(room.max(1));
    if room == 0 || bytes.len() as u64 > MAX_WHOLE || count > usize::from(u16::MAX) || count < 2 {
        return Err(Refused::Build);
    }
    let whole = id(bytes);
    let mut out = Vec::with_capacity(count);
    for (n, chunk) in bytes.chunks(room).enumerate() {
        let piece = Piece {
            number: n as u16,
            count: count as u16,
            at: (n * room) as u64,
            whole: bytes.len() as u64,
            id: whole,
        };
        out.push(Source {
            name: s.name.clone(),
            kind: s.kind,
            exec: s.exec,
            bytes: chunk,
            piece: Some(piece),
        });
    }
    Ok(out)
}
