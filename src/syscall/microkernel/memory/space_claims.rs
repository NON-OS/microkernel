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

//! Which lock each address space waits on: a slot claimed by its exact
//! ASID, shared only by callers of that one space and freed when the last
//! lets go. Two spaces never share a slot, so a call of one process never
//! waits behind a long walk of another. Pure, so kernel_proofs runs this
//! file as the kernel does (mprotect_rule/space_model.rs, claim_tests.rs).

/// Tries a caller makes for a slot before it gives up. A slot per CPU is
/// free whenever every caller holds its CPU (space_lock.rs); a caller that
/// finds none this many times answers EAGAIN rather than spin for ever.
pub(crate) const CLAIM_TRIES: u32 = 1 << 20;

/// The slot `try_claim` finds within CLAIM_TRIES tries, `between` run after
/// each try that found none. None when no try found one: the caller then
/// has claimed nothing and changes nothing.
pub(crate) fn claim_within(
    mut try_claim: impl FnMut() -> Option<usize>,
    mut between: impl FnMut(),
) -> Option<usize> {
    for _ in 0..CLAIM_TRIES {
        if let Some(slot) = try_claim() {
            return Some(slot);
        }
        between();
    }
    None
}

/// The slots and who has each: the ASID, and how many callers hold or wait
/// for its lock. A slot with no caller is free, whatever ASID it names.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) struct Claims<const N: usize> {
    asid: [u32; N],
    users: [u32; N],
}

impl<const N: usize> Claims<N> {
    pub(crate) const fn new() -> Self {
        Self { asid: [0; N], users: [0; N] }
    }

    /// The slot of `asid`, counted for one more caller: the one it has, or
    /// else a free one. None when every slot is had by another space, which
    /// cannot be while there are at least as many slots as callers at once.
    pub(crate) fn claim(&mut self, asid: u32) -> Option<usize> {
        let had = (0..N).find(|&i| self.users[i] > 0 && self.asid[i] == asid);
        let slot = had.or_else(|| (0..N).find(|&i| self.users[i] == 0))?;
        self.asid[slot] = asid;
        self.users[slot] = self.users[slot].saturating_add(1);
        Some(slot)
    }

    /// One caller of `slot` done with it.
    pub(crate) fn release(&mut self, slot: usize) {
        if let Some(users) = self.users.get_mut(slot) {
            *users = users.saturating_sub(1);
        }
    }
}
