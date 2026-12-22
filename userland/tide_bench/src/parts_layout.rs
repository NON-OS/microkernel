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
//! Where each piece of a span goes: the buffer sized and aligned for
//! O_DIRECT, the bytes no part covers zeroed, and the reads that fill the rest.

use crate::direct::ALIGN;
use crate::parts::Part;
use tide_engine::tide::{IoError, SpanBuf};

/// Bytes of one piece: whole aligned blocks, as O_DIRECT needs.
pub const PIECE: usize = 8 << 20;

/// One piece of a span: `len` bytes of part `part` from `at`, into the
/// window of the buffer from `from`; the first `need` are in the file, and
/// the rest of the piece is zeroed once read.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub part: usize,
    pub at: u64,
    pub from: usize,
    pub len: usize,
    pub need: usize,
}

/// Sizes `buf` for the span, zeroes the bytes no part covers, and gives
/// the pieces to read, in order, none overlapping.
pub fn layout(
    parts: &[Part],
    (start, end): (u64, u64),
    buf: &mut SpanBuf,
    piece: usize,
) -> Result<Vec<Piece>, IoError> {
    if parts.last().is_none_or(|p| end > p.start + p.len) {
        return Err(IoError::Range);
    }
    let base = start / ALIGN * ALIGN;
    let len = (end - base).div_ceil(ALIGN) * ALIGN;
    let size = usize::try_from(len).map_err(|_| IoError::Memory)?;
    buf.bytes.resize(size + ALIGN as usize, 0);
    buf.start = (ALIGN as usize - buf.bytes.as_ptr() as usize % ALIGN as usize) % ALIGN as usize;
    (buf.base, buf.len) = (base, size);
    let window = &mut buf.bytes[buf.start..buf.start + size];
    let (piece, mut known, mut out) = (piece.max(ALIGN as usize), 0usize, Vec::new());
    for (k, p) in parts.iter().enumerate() {
        let (from, to) = (base.max(p.start), (base + len).min(p.start + p.len));
        if from >= to {
            continue;
        }
        let (at0, want) = ((from - base) as usize, (to - from) as usize);
        window[known.min(at0)..at0].fill(0);
        // The last block of a part may run past the end of its file.
        let ask = want.div_ceil(ALIGN as usize) * ALIGN as usize;
        for off in (0..ask).step_by(piece) {
            let n = piece.min(ask - off);
            let need = want.saturating_sub(off).min(n);
            out.push(Piece {
                part: k,
                at: from - p.start + off as u64,
                from: at0 + off,
                len: n,
                need,
            });
        }
        known = at0 + ask;
    }
    window[known..].fill(0);
    Ok(out)
}
