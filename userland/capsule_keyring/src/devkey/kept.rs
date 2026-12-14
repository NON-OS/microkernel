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
//! The receipts quoted at publish (ADR 0003), one for each Terminal at most:
//! Held, then Asked for the ticket of a publish whose anchor 3 is its hash,
//! then Approved, and handed out only then, once. A proposal with another
//! anchor 3, a refusal, a withdrawal or STALE_MS without a step wipes it.

use alloc::vec::Vec;

use super::pending::{SLOTS, STALE_MS};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Held,
    Asked(u64),
    Approved,
}

pub struct Kept {
    pid: u32,
    hash: [u8; 32],
    receipt: Vec<u8>,
    stage: Stage,
    at_ms: u64,
}

#[derive(Default)]
pub struct KeptTable {
    slots: [Option<Kept>; SLOTS],
}

fn wipe(slot: &mut Option<Kept>) {
    if let Some(k) = slot.as_mut() {
        crate::wipe::wipe(&mut k.receipt[..]);
    }
    *slot = None;
}

impl KeptTable {
    pub const fn new() -> Self {
        Self { slots: [None, None, None, None] }
    }

    fn slot(&mut self, pid: u32) -> Option<&mut Option<Kept>> {
        self.slots.iter_mut().find(|s| s.as_ref().is_some_and(|k| k.pid == pid))
    }

    /// Wipes every receipt whose last step was more than STALE_MS ago.
    pub fn sweep(&mut self, now_ms: u64) {
        for slot in self.slots.iter_mut() {
            if slot.as_ref().is_some_and(|k| now_ms.saturating_sub(k.at_ms) > STALE_MS) {
                wipe(slot);
            }
        }
    }

    /// Keeps `receipt` for `pid` in place of the one it had; false when
    /// every slot is taken by another asker.
    pub fn put(&mut self, pid: u32, hash: [u8; 32], receipt: Vec<u8>, now_ms: u64) -> bool {
        self.sweep(now_ms);
        if let Some(old) = self.slot(pid) {
            wipe(old);
        }
        let Some(free) = self.slots.iter_mut().find(|s| s.is_none()) else { return false };
        *free = Some(Kept { pid, hash, receipt, stage: Stage::Held, at_ms: now_ms });
        true
    }

    /// Whether the receipt `pid` holds is the one `anchor` names; a held
    /// receipt that another anchor names is wiped.
    pub fn matches(&mut self, pid: u32, anchor: Option<[u8; 32]>, now_ms: u64) -> bool {
        self.sweep(now_ms);
        let Some(slot) = self.slot(pid) else { return false };
        let same = slot.as_ref().is_some_and(|k| Some(k.hash) == anchor && k.stage == Stage::Held);
        if !same {
            wipe(slot);
        }
        same
    }

    /// The ask on the strip for the receipt `pid` holds.
    pub fn asked(&mut self, pid: u32, ticket: u64, now_ms: u64) {
        if let Some(Some(k)) = self.slot(pid) {
            k.stage = Stage::Asked(ticket);
            k.at_ms = now_ms;
        }
    }

    /// The final answer to `ticket`: the receipt asked with it is marked
    /// approved, or wiped.
    pub fn answered(&mut self, ticket: u64, approved: bool, now_ms: u64) {
        let asked = Stage::Asked(ticket);
        for slot in self.slots.iter_mut() {
            match slot.as_mut() {
                Some(k) if k.stage == asked && approved => {
                    k.stage = Stage::Approved;
                    k.at_ms = now_ms;
                }
                Some(k) if k.stage == asked => wipe(slot),
                _ => {}
            }
        }
    }

    /// The approved receipt of `pid`, handed out once.
    pub fn take(&mut self, pid: u32, now_ms: u64) -> Option<Vec<u8>> {
        self.sweep(now_ms);
        let approved =
            |s: &&mut Option<Kept>| s.as_ref().is_some_and(|k| k.stage == Stage::Approved);
        self.slot(pid).filter(approved)?.take().map(|k| k.receipt)
    }
}
