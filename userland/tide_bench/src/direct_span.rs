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
//! A span the reader of the tide has in flight, and the reading of one of
//! its pieces: the last piece read hands the whole span back.

use crate::parts::{read_piece, Part, Piece};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use tide_engine::tide::{IoError, SpanBuf};

pub(crate) type Done = (u64, Result<SpanBuf, IoError>);

/// A span being read: its buffer, kept here and never resized until the
/// last of its pieces is in, and how many are left.
pub(crate) struct Span {
    pub(crate) place: u64,
    /// The bytes the span asks for, counted once it is read.
    pub(crate) bytes: u64,
    pub(crate) buf: Mutex<Option<SpanBuf>>,
    pub(crate) window: *mut u8,
    pub(crate) left: AtomicUsize,
    pub(crate) failed: AtomicBool,
}

// SAFETY: `window` points into the heap block of `buf`, which nothing moves
// or frees while a piece is unread; each piece writes its own bytes of it.
unsafe impl Send for Span {}
// SAFETY: as above; the pieces of a span never overlap (`layout`).
unsafe impl Sync for Span {}

pub(crate) type Job = (Arc<Span>, Piece);

/// Reads one piece; the last piece of a span hands the span back.
pub(crate) fn serve(parts: &[Part], (span, p): Job, read: &AtomicU64, outbox: &Sender<Done>) {
    // SAFETY: the piece lies inside the window of the span (`layout`), no
    // other piece writes its bytes, and the buffer is not touched elsewhere
    // until `left` reaches zero below.
    let into = unsafe { std::slice::from_raw_parts_mut(span.window.add(p.from), p.len) };
    if !matches!(parts.get(p.part).map(|part| read_piece(part, &p, into)), Some(Ok(()))) {
        span.failed.store(true, Ordering::Relaxed);
    }
    if span.left.fetch_sub(1, Ordering::AcqRel) == 1 {
        read.fetch_add(span.bytes, Ordering::Relaxed);
        let buf = span.buf.lock().ok().and_then(|mut b| b.take());
        let r = buf.filter(|_| !span.failed.load(Ordering::Relaxed)).ok_or(IoError::Device);
        let _ = outbox.send((span.place, r));
    }
}
