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
//! `ahead` reader: the host thread that reads each queued span into its
//! slot.

use super::ahead_shared::{Shared, FAILED, READ};
use super::{PartRead, Parts};
use crate::pool::{settle, Park};
use alloc::sync::Arc;
use core::sync::atomic::Ordering;

/// The side of the reader: a host thread runs `serve` until the side of the tide is
/// dropped. It alone reads the model.
pub struct Reader<R, P> {
    pub(super) shared: Arc<Shared<P>>,
    pub(super) parts: Parts<R>,
}

impl<R: PartRead, P: Park> Reader<R, P> {
    /// The parts back, for a host that could not start the thread of the reader.
    pub fn into_parts(self) -> Parts<R> {
        self.parts
    }

    /// Reads each queued span in order into its slot, sleeping while none
    /// waits; returns once the side of the tide is gone.
    pub fn serve(mut self) {
        let mut seen = self.shared.posted.load(Ordering::Acquire);
        loop {
            let next = self.shared.queue.with(|q| q.pop_front());
            let Some(slot) = next else {
                if self.shared.stop.load(Ordering::Acquire) {
                    return;
                }
                let now = settle(&self.shared.posted, |p| p != seen);
                if now == seen {
                    self.shared.park.wait(&self.shared.posted, seen);
                }
                seen = self.shared.posted.load(Ordering::Acquire);
                continue;
            };
            // SAFETY: the slot is WANTED, so only this side touches `buf`.
            let buf = unsafe { &mut *slot.buf.get() };
            let range = &mut buf.bytes[buf.start..buf.start + buf.len];
            let done = if self.parts.read_into(slot.start, range).is_ok() {
                self.shared.read.fetch_add(buf.len as u64, Ordering::Relaxed);
                READ
            } else {
                FAILED
            };
            slot.state.store(done, Ordering::Release);
            self.shared.park.wake_all(&slot.state);
        }
    }
}
