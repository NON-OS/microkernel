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
//! Reads started ahead of the compute: the tide side posts each span it
//! will need, in order, to a reader a host thread runs (`Reader::serve`),
//! and takes them in that order once read, so the next unit is read while
//! this one computes. Waiting, on either side, polls a while and then
//! sleeps as the host `Park` says.

use super::ahead_shared::{Reader, Shared, Slot, FAILED, NO_MEMORY, WANTED};
use super::{IoError, PartRead, Parts, Prefetch, SpanBuf};
use crate::pool::{settle, Park};
use alloc::collections::VecDeque;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicU32, Ordering};

/// The tide side of reads started ahead.
pub struct Ahead<P: Park> {
    shared: Arc<Shared<P>>,
    pending: VecDeque<Arc<Slot>>,
    free: Vec<SpanBuf>,
}

/// The two sides over `parts`those of : the tide, a `Prefetch`, and those of the reader,
/// for a host thread to run.
pub fn ahead<R: PartRead, P: Park>(parts: Parts<R>, park: P) -> (Ahead<P>, Reader<R, P>) {
    let shared = Arc::new(Shared::new(park));
    let reader = Reader { shared: Arc::clone(&shared), parts };
    (Ahead { shared, pending: VecDeque::new(), free: Vec::new() }, reader)
}

impl<R: PartRead, P: Park> Reader<R, P> {
    /// The parts back, for a host that could not start the thread of the reader.
    pub fn into_parts(self) -> Parts<R> {
        self.parts
    }
}

impl<P: Park> Ahead<P> {
    /// Posts `start..end` into a free buffer; the slot it is read into.
    fn post(&mut self, start: u64, end: u64) -> Arc<Slot> {
        let len = end.saturating_sub(start) as usize;
        let Ok(mut buf) = super::buf_pick::pick(&mut self.free, len) else {
            // No room for the span: a slot that is never posted, already failed.
            let none = SpanBuf::new();
            return Arc::new(Slot {
                state: AtomicU32::new(NO_MEMORY),
                start,
                buf: UnsafeCell::new(none),
            });
        };
        (buf.base, buf.start, buf.len) = (start, 0, len);
        let slot =
            Arc::new(Slot { state: AtomicU32::new(WANTED), start, buf: UnsafeCell::new(buf) });
        self.shared.post(Arc::clone(&slot));
        slot
    }

    /// `slot` buffer once read.
    fn wait(&self, slot: &Slot) -> Result<SpanBuf, IoError> {
        while settle(&slot.state, |s| s != WANTED) == WANTED {
            self.shared.park.wait(&slot.state, WANTED);
        }
        // SAFETY: the reader stored READ or FAILED (Acquire in `settle`)
        // after its last touch of `buf`; it touches the slot no more.
        let buf = core::mem::take(unsafe { &mut *slot.buf.get() });
        match slot.state.load(Ordering::Acquire) {
            FAILED => Err(IoError::Device),
            NO_MEMORY => Err(IoError::Memory),
            _ => Ok(buf),
        }
    }
}

impl<P: Park> Prefetch for Ahead<P> {
    fn start(&mut self, start: u64, end: u64) {
        let slot = self.post(start, end);
        self.pending.push_back(slot);
    }

    fn take(&mut self) -> Result<SpanBuf, IoError> {
        let slot = self.pending.pop_front().ok_or(IoError::Device)?;
        self.wait(&slot)
    }

    fn give(&mut self, buf: SpanBuf) {
        self.free.push(buf);
    }

    /// Queued behind the spans already started, which the tide takes next.
    fn read_at(&mut self, offset: u64, out: &mut [u8]) -> Result<(), IoError> {
        let slot = self.post(offset, offset + out.len() as u64);
        let buf = self.wait(&slot)?;
        out.copy_from_slice(&buf.bytes[..out.len()]);
        self.free.push(buf);
        Ok(())
    }

    fn bytes_read(&self) -> u64 {
        self.shared.read.load(Ordering::Relaxed)
    }
}

impl<P: Park> Drop for Ahead<P> {
    /// The reader returns once the spans queued are read.
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
        self.shared.posted.fetch_add(1, Ordering::Release);
        self.shared.park.wake_all(&self.shared.posted);
    }
}
