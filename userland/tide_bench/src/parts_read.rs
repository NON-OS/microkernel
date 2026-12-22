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

use crate::parts::Part;
use crate::parts_layout::{layout, Piece};
use std::os::unix::fs::FileExt;
use std::sync::Mutex;
use tide_engine::tide::{IoError, SpanBuf};

pub use crate::parts_layout::PIECE;

/// Pieces read at once for one span by `fill`.
const LANES: usize = 4;

/// Reads `start..end` of the span into `buf`, widened to whole aligned
/// blocks (O_DIRECT reads nothing else); bytes past the end of a part are zero.
pub fn fill(parts: &[Part], start: u64, end: u64, buf: &mut SpanBuf) -> Result<(), IoError> {
    fill_in(parts, (start, end), buf, (PIECE, LANES))
}

/// `fill`, in pieces of `piece` bytes (a multiple of ALIGN), `lanes` of
/// them read at once, each lane taking the next piece when it is done.
pub fn fill_in(
    parts: &[Part],
    span: (u64, u64),
    buf: &mut SpanBuf,
    (piece, lanes): (usize, usize),
) -> Result<(), IoError> {
    let pieces = layout(parts, span, buf, piece)?;
    let window = &mut buf.bytes[buf.start..buf.start + buf.len];
    let mut rest = window;
    let mut jobs = Vec::with_capacity(pieces.len());
    let mut done = 0;
    for p in &pieces {
        let (_, tail) = core::mem::take(&mut rest).split_at_mut(p.from - done);
        let (into, after) = tail.split_at_mut(p.len);
        jobs.push((*p, into));
        (rest, done) = (after, p.from + p.len);
    }
    let next = Mutex::new(jobs.into_iter());
    let lane = || loop {
        let Some((p, into)) = next.lock().map_err(|_| IoError::Device)?.next() else {
            return Ok(());
        };
        read_piece(&parts[p.part], &p, into)?;
    };
    if lanes.min(pieces.len()) <= 1 {
        return lane();
    }
    std::thread::scope(|s| {
        let all: Vec<_> = (0..lanes.min(pieces.len())).map(|_| s.spawn(lane)).collect();
        all.into_iter().try_for_each(|l| l.join().map_err(|_| IoError::Device)?)
    })
}

/// Reads piece `p` of `part` into `into` (its `len` bytes): the first
/// `need` from the file, a read at its end stopping short, and the rest zeroed.
pub fn read_piece(part: &Part, p: &Piece, into: &mut [u8]) -> Result<(), IoError> {
    let mut got = 0usize;
    while got < p.need {
        match part.file.read_at(&mut into[got..], p.at + got as u64) {
            Ok(0) => return Err(IoError::Range),
            Ok(n) => got += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return Err(IoError::Device),
        }
    }
    into[p.need..].fill(0);
    Ok(())
}
