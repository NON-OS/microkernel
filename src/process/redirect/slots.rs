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

//! The per-thread save slots of `MkThreadRedirect`, made when a thread is
//! marked, in the system call. Delivery at the tick only clears a mark and
//! saves into a slot that exists, so it never allocates or fails for memory.

use alloc::boxed::Box;
use alloc::collections::btree_map::Entry;
use alloc::collections::BTreeMap;

/// The mark of a thread, the context a delivery took until resumed, its FPU area.
pub struct Slot<C, F> {
    pub marked: bool,
    pub held: Option<C>,
    pub fpu: Box<F>,
}

/// Every thread slot, the count of marks, and of marks dropped at delivery.
pub struct Slots<C, F> {
    map: BTreeMap<u32, Slot<C, F>>,
    marked: usize,
    dropped: u64,
}

impl<C, F> Default for Slots<C, F> {
    fn default() -> Self {
        Self::new()
    }
}

impl<C, F> Slots<C, F> {
    pub const fn new() -> Self {
        Self { map: BTreeMap::new(), marked: 0, dropped: 0 }
    }

    /// Mark `tid`, making its slot with `blank` when it has none. System-call
    /// side: the only place a slot is made. None, with nothing marked, when
    /// `blank` finds no memory; a thread with a slot never calls it.
    pub fn mark(&mut self, tid: u32, blank: impl FnOnce() -> Option<Box<F>>) -> Option<()> {
        let slot = match self.map.entry(tid) {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => e.insert(Slot { marked: false, held: None, fpu: blank()? }),
        };
        if !slot.marked {
            slot.marked = true;
            self.marked += 1;
        }
        Some(())
    }

    /// Whether any thread is marked.
    pub const fn any(&self) -> bool {
        self.marked != 0
    }

    /// Whether `tid` has a slot.
    pub fn has(&self, tid: u32) -> bool {
        self.map.contains_key(&tid)
    }

    /// Whether `tid` is marked.
    pub fn marked(&self, tid: u32) -> bool {
        self.map.get(&tid).is_some_and(|s| s.marked)
    }

    /// Whether `tid` holds a context a delivery took and no resume returned.
    pub fn pending(&self, tid: u32) -> bool {
        self.map.get(&tid).is_some_and(|s| s.held.is_some())
    }

    /// Tick side: clear `tid` mark and give its slot to save into. None
    /// when it is not marked; a marked slot that still holds a context is
    /// unmarked and counted as dropped.
    pub fn take(&mut self, tid: u32) -> Option<&mut Slot<C, F>> {
        let slot = self.map.get_mut(&tid).filter(|s| s.marked)?;
        slot.marked = false;
        self.marked -= 1;
        if slot.held.is_some() {
            self.dropped += 1;
            return None;
        }
        Some(slot)
    }

    /// Tick side: count a mark taken and not delivered.
    pub fn drop_taken(&mut self) {
        self.dropped += 1;
    }

    /// The context `tid` was taken from, and its FPU area, for the resume,
    /// which may move parts of the area back into the thread (aarch64 SME).
    pub fn resume(&mut self, tid: u32) -> Option<(C, &mut F)> {
        let slot = self.map.get_mut(&tid)?;
        let held = slot.held.take()?;
        Some((held, &mut slot.fpu))
    }

    /// The thread is gone, and its slot with it.
    pub fn forget(&mut self, tid: u32) -> Option<Slot<C, F>> {
        let slot = self.map.remove(&tid)?;
        if slot.marked {
            self.marked -= 1;
        }
        Some(slot)
    }

    /// Marks taken at delivery and not delivered.
    pub const fn dropped(&self) -> u64 {
        self.dropped
    }
}
