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
//! Experts read ahead on a prediction: a layer whose next layer is held
//! predicts that layer experts from its own hidden state and starts their
//! reads behind its own, so they are read while it computes. The next layer
//! takes them before anything else and keeps them, marked as read ahead,
//! so the cache counts how many a wave then asked for.

use super::recent::Recent;
use super::{IoError, Prefetch};
use alloc::vec::Vec;

impl Recent {
    /// Notes that `layer` `expert` is being read ahead in `spans` reads,
    /// started after every read noted before it.
    pub(super) fn note_ahead(&mut self, layer: usize, expert: usize, spans: usize) {
        self.pending.push(((layer, expert), spans));
        self.predicted += 1;
    }

    /// Takes every expert read ahead from `io`, in the order the reads were
    /// started, and keeps each; buffers not kept go back to the reader.
    pub(super) fn arrive(&mut self, io: &mut dyn Prefetch) -> Result<(), IoError> {
        for ((layer, expert), n) in core::mem::take(&mut self.pending) {
            let bufs = (0..n).map(|_| io.take()).collect::<Result<Vec<_>, _>>()?;
            for b in self.keep_as(layer, expert, bufs, true) {
                io.give(b);
            }
        }
        Ok(())
    }
}
