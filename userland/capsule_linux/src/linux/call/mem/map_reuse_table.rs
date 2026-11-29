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

//! The freed spans map_reuse.rs offers again, per guest process, with no
//! guest state, so the host proofs hold it (capsule_linux_proofs).

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

/// The most freed spans kept for a process, newest last.
pub const KEEP: usize = 64;

/// Each live process's freed spans, `(at, span)`, page-rounded.
pub struct Table(BTreeMap<u32, Vec<(u64, u64)>>);

impl Table {
    pub const fn new() -> Self {
        Table(BTreeMap::new())
    }

    /// `pid` gave back `[at, at + span)`; the oldest span goes past KEEP.
    pub fn freed(&mut self, pid: u32, at: u64, span: u64) {
        let spans = self.0.entry(pid).or_default();
        if spans.len() >= KEEP {
            spans.remove(0);
        }
        spans.push((at, span));
    }

    /// A freed span of `pid` with room for `span` that `taken` says nothing
    /// holds now, newest first; what is left of it stays offered.
    pub fn take(&mut self, pid: u32, span: u64, taken: impl Fn(u64, u64) -> bool) -> Option<(u64, u64)> {
        let spans = self.0.get_mut(&pid)?;
        let i = spans.iter().rposition(|&(at, room)| room >= span && !taken(at, span))?;
        let (at, room) = spans[i];
        match room > span {
            true => spans[i] = (at + span, room - span),
            false => _ = spans.remove(i),
        }
        Some((at, span))
    }

    /// `pid` has ended: nothing of it is kept.
    pub fn forget(&mut self, pid: u32) {
        self.0.remove(&pid);
    }

    /// How many processes have spans kept.
    pub fn processes(&self) -> usize {
        self.0.len()
    }
}

impl Default for Table {
    fn default() -> Self {
        Self::new()
    }
}
