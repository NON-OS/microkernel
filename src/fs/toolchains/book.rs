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

//! What the kernel knows of the chunk hashes of each bundle (adr/0024),
//! pure, so `kernel_proofs` holds it: not read yet, being read by one
//! caller, held for the boot once they matched the root, or refused for the
//! boot. A refusal is never undone, and hashes once held are never
//! replaced. One caller at a time reads the hashes of a bundle, so the
//! buffer for them is allocated once; the claim names its thread, so the
//! claim of a thread that died is taken over, never held for the boot.

use alloc::vec::Vec;

/// The hashes of one bundle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Look<H> {
    Unread,
    /// The thread of this pid is reading them; another is told to come
    /// back, unless that thread is dead.
    Reading(u32),
    Held(H),
    Refused,
}

/// One `Look` for each bundle of the list, by its index.
pub(crate) struct Book<H> {
    slots: Vec<Look<H>>,
}

impl<H: Clone> Book<H> {
    /// Every bundle unread.
    pub(crate) fn new(bundles: usize) -> Self {
        Book { slots: (0..bundles).map(|_| Look::Unread).collect() }
    }

    /// The hashes of bundle `i`; a bundle past the list is refused.
    pub(crate) fn look(&self, i: usize) -> Look<H> {
        self.slots.get(i).cloned().unwrap_or(Look::Refused)
    }

    /// Thread `caller` asks to read the hashes of bundle `i`. Unread, or
    /// Reading by `dead`, a thread the caller found dead, answers Unread and
    /// marks them Reading by the caller, who reads them; any other state is
    /// answered as it is.
    pub(crate) fn claim(&mut self, i: usize, caller: u32, dead: Option<u32>) -> Look<H> {
        let now = self.look(i);
        let free = match now {
            Look::Unread => true,
            Look::Reading(p) => dead == Some(p),
            _ => false,
        };
        match self.slots.get_mut(i) {
            Some(slot) if free => {
                *slot = Look::Reading(caller);
                Look::Unread
            }
            _ => now,
        }
    }

    /// The read of the claim of `caller` failed: the hashes are unread
    /// again, unless another thread took the claim over.
    pub(crate) fn release(&mut self, i: usize, caller: u32) {
        if let Some(slot) = self.slots.get_mut(i) {
            if matches!(slot, Look::Reading(p) if *p == caller) {
                *slot = Look::Unread;
            }
        }
    }

    /// Thread `pid` died: each claim it held is unread again.
    pub(crate) fn forget(&mut self, pid: u32) {
        for slot in self.slots.iter_mut() {
            if matches!(slot, Look::Reading(p) if *p == pid) {
                *slot = Look::Unread;
            }
        }
    }

    /// Hashes that matched the root: held for a bundle being read. A refused
    /// bundle stays refused and held hashes stay; the answer is what holds.
    pub(crate) fn hold(&mut self, i: usize, hashes: H) -> Look<H> {
        if let Some(slot) = self.slots.get_mut(i) {
            if matches!(slot, Look::Reading(_)) {
                *slot = Look::Held(hashes);
            }
        }
        self.look(i)
    }

    /// Refuses bundle `i` for the boot; true when it was not refused yet.
    pub(crate) fn refuse(&mut self, i: usize) -> bool {
        match self.slots.get_mut(i) {
            Some(slot) if !matches!(slot, Look::Refused) => {
                *slot = Look::Refused;
                true
            }
            _ => false,
        }
    }
}
