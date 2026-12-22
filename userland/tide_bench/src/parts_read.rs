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
//! A span of the model files read into one buffer, in pieces read at once:
//! a unit of the tide is one span of tens to hundreds of MiB, and one read
//! of it keeps one request in flight, which a mirror serves from one drive.
//! Pieces read together keep the queues of every drive full.

use crate::direct::ALIGN;
use crate::parts::Part;
use std::os::unix::fs::FileExt;
use std::sync::Mutex;
use tide_engine::tide::{IoError, SpanBuf};

/// Bytes of one piece: whole aligned blocks, as O_DIRECT needs.
pub const PIECE: usize = 8 << 20;

/// Pieces read at once for one span by `fill`.
const LANES: usize = 4;

/// Reads `start..end` of the span into `buf`, widened to whole aligned
/// blocks (O_DIRECT reads nothing else); bytes past the end of a part are zero.
pub fn fill(parts: &[Part], start: u64, end: u64, buf: &mut SpanBuf) -> Result<(), IoError> {
    fill_in(parts, (start, end), buf, (PIECE, LANES))
}

/// `fill`, in pieces of `piece` bytes (a multiple of ALIGN), `lanes` of
/// them read at once.
pub fn fill_in(
    parts: &[Part],
    (start, end): (u64, u64),
    buf: &mut SpanBuf,
    (piece, lanes): (usize, usize),
) -> Result<(), IoError> {
    let base = start / ALIGN * ALIGN;
    let len = (end - base).div_ceil(ALIGN) * ALIGN;
    let size = usize::try_from(len).map_err(|_| IoError::Memory)?;
    buf.bytes.resize(size + ALIGN as usize, 0);
    buf.start = (ALIGN as usize - buf.bytes.as_ptr() as usize % ALIGN as usize) % ALIGN as usize;
    buf.base = base;
    buf.len = size;
    let window = &mut buf.bytes[buf.start..buf.start + size];
    // Only the bytes no part covers are zeroed, not the whole buffer first.
    let mut known = 0usize;
    for p in parts {
        let (from, to) = (base.max(p.start), (base + len).min(p.start + p.len));
        if from >= to {
            continue;
        }
        let (at0, want) = ((from - base) as usize, (to - from) as usize);
        window[known.min(at0)..at0].fill(0);
        // Both ends of the read are aligned in the part; its last block may
        // run past the end of the file, where reads stop, and is zeroed after.
        let ask = want.div_ceil(ALIGN as usize) * ALIGN as usize;
        read_pieces(p, from - p.start, &mut window[at0..at0 + ask], want, (piece, lanes))?;
        window[at0 + want..at0 + ask].fill(0);
        known = at0 + ask;
    }
    window[known..].fill(0);
    if parts.last().is_none_or(|p| end > p.start + p.len) {
        return Err(IoError::Range);
    }
    Ok(())
}

/// `want` bytes of `p` from `at` into `into`, in pieces read by up to
/// `lanes` threads at once. Each takes the next piece when it is done, so
/// none sits idle while another still has pieces left.
fn read_pieces(
    p: &Part,
    at: u64,
    into: &mut [u8],
    want: usize,
    (piece, lanes): (usize, usize),
) -> Result<(), IoError> {
    let piece = piece.max(ALIGN as usize);
    let count = into.len().div_ceil(piece);
    let next = Mutex::new(into.chunks_mut(piece).enumerate());
    let lane = || loop {
        let Some((k, chunk)) = next.lock().map_err(|_| IoError::Device)?.next() else {
            return Ok(());
        };
        let off = k * piece;
        read_all(p, at + off as u64, chunk, want.saturating_sub(off))?;
    };
    if lanes.min(count) <= 1 {
        return lane();
    }
    std::thread::scope(|s| {
        let all: Vec<_> = (0..lanes.min(count)).map(|_| s.spawn(lane)).collect();
        all.into_iter().try_for_each(|l| l.join().map_err(|_| IoError::Device)?)
    })
}

/// Reads into `into` from `at` until `need` bytes (at most its length) are
/// in; a read at the end of the file stops short, and that is enough.
fn read_all(p: &Part, at: u64, into: &mut [u8], need: usize) -> Result<(), IoError> {
    let need = need.min(into.len());
    let mut got = 0usize;
    while got < need {
        match p.file.read_at(&mut into[got..], at + got as u64) {
            Ok(0) => return Err(IoError::Range),
            Ok(n) => got += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return Err(IoError::Device),
        }
    }
    Ok(())
}
