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

//! What a receive or a notification wait took and could not write out to
//! its caller (the buffer unmapped by another thread while it slept), kept
//! for the next call of that thread through the same slot. The delivery has
//! happened by then: the sender was released and the bits cleared, so a
//! fault on the way out lost them. Pure, so a host test runs it.

use alloc::collections::BTreeMap;

/// A message received (any payload) or notification bits taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept<G> {
    Got(G),
    Bits(u64),
}

#[derive(Clone, Copy, Debug)]
struct Entry<G> {
    key: usize,
    object: u64,
    kept: Kept<G>,
}

/// One entry per thread and slot.
pub(crate) struct Shelf<G> {
    by: BTreeMap<(u32, u32), Entry<G>>,
}

impl<G: Copy> Shelf<G> {
    pub(crate) const fn new() -> Self {
        Shelf { by: BTreeMap::new() }
    }

    /// Keep `kept` for thread `tid` of the process `key`, taken through
    /// `slot`, which named `object`. Bits join bits kept there before; a
    /// message is kept until it is taken, a second one never replaces it
    /// (the next receive returns the first before it waits again).
    pub(crate) fn keep(&mut self, key: usize, tid: u32, slot: u32, object: u64, kept: Kept<G>) {
        let e = self.by.entry((tid, slot)).or_insert(Entry { key, object, kept });
        if (e.key, e.object) != (key, object) {
            *e = Entry { key, object, kept };
            return;
        }
        if let (Kept::Bits(old), Kept::Bits(new)) = (e.kept, kept) {
            e.kept = Kept::Bits(old | new);
        }
    }

    /// What `tid` of `key` kept through `slot`, taken, if the slot still
    /// names the same object with every right in `need` (`now`: the slot
    /// object and rights). An entry of another process at a reused id, or
    /// for a slot that names another object now, or the same one without
    /// the right to receive or wait on it, is dropped.
    pub(crate) fn take(&mut self, key: usize, tid: u32, slot: u32, now: Option<(u64, u16)>, need: u16) -> Option<Kept<G>> {
        let e = self.by.remove(&(tid, slot))?;
        let held = now.is_some_and(|(object, rights)| object == e.object && rights & need == need);
        (e.key == key && held).then_some(e.kept)
    }

    /// Thread `tid` ended: nothing is kept for it.
    pub(crate) fn forget(&mut self, tid: u32) {
        self.by.retain(|&(t, _), _| t != tid);
    }
}
