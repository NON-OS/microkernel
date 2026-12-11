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

//! The class mask of a process after its table opened. The table opens under the
//! word the process was created with; the spawn manifest, and later grants
//! and revokes, change that word, and the table follows it here. A class the
//! new mask no longer admits takes every capability of that class out of the
//! table, as `Formal.Cap` mask rule (verified, the manifest and the
//! ceiling, all three) admits none of them: each is deleted through `step`,
//! what was derived from it hanging off its own parent, and a thread
//! blocked through one runs again.

use super::ipc::cancel_gone;
use super::life::Held;
use super::slot::reparent;
use super::step::step;
use super::types::{Call, Pid, SlotRef};

/// Whether a capability of `class` is outside `mask`.
const fn shut_out(mask: u64, class: u8) -> bool {
    class >= 64 || (mask >> class) & 1 == 0
}

/// Set `pid` class mask to `mask`, for the process `key`; a table it
/// does not hold is left alone. Returns how many capabilities went.
pub fn set_mask(h: &mut Held, pid: Pid, key: usize, mask: u64) -> usize {
    if !h.owned(pid, key) {
        return 0;
    }
    let i = pid as usize;
    h.tables[i].mask = mask;
    let mut gone = 0;
    for slot in 1..h.tables[i].slots.len() {
        let Some(k) = h.tables[i].slots[slot] else { continue };
        if !shut_out(mask, k.class) {
            continue;
        }
        let call = Call::Delete { slot: slot as u32 };
        if step(&mut h.tables, &mut h.clock, pid, call).is_err() {
            /*
             * Refused only when the step clock is spent; the slot goes all
             * the same, its children on its parent, as close does.
             */
            let at = SlotRef { pid, handle: slot as u32 };
            if !reparent(&mut h.tables, at, k.parent) {
                super::slot::adopt_all(&mut h.tables, at, k.parent);
            }
            super::slot::put(&mut h.tables, SlotRef { pid, handle: slot as u32 }, None);
        }
        gone += 1;
    }
    if gone > 0 {
        cancel_gone(&h.tables, &mut h.ipc);
    }
    gone
}
