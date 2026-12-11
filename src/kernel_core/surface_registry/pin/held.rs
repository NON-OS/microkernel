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

//! `Held`: the surface frames an munmap must not free, gathered under the
//! gate: attached views, owned surfaces still attached elsewhere, frames
//! kept at exit and sibling orphans; `holds` tests one unmapped frame.

use alloc::vec::Vec;

use crate::memory::addr::PhysAddr;
use crate::smp::lock_responsive;

use super::claim_owned::claim_owned;
use super::foreign_windows::foreign_windows;
use super::gate::GATE;
use super::kept::kept_of;
use super::orphan_settle::settle;
use super::own_orphans::OwnOrphans;
use super::window::Window;

/*
 * The surface frames an munmap of `pid` must not free: those it attached from
 * another owner, its own another process still has attached, and those its
 * exit left to `reclaim`, which a thread still in munmap freed again,
 * and its own a sibling thread orphaned a moment before.
 */
pub struct Held {
    windows: Vec<Window>,
    kept: Vec<PhysAddr>,
    own: OwnOrphans,
}

impl Held {
    pub fn collect(pid: u32, addr: u64, len: u64) -> Self {
        let end = addr.saturating_add(len);
        let mut windows = Vec::new();
        let _gate = lock_responsive(&GATE);
        claim_owned(pid, addr, end, &mut windows);
        foreign_windows(pid, addr, end, &mut windows);
        let kept = super::super::space::tables_of(pid).map(kept_of).unwrap_or_default();
        Self { windows, kept, own: OwnOrphans::gather(pid) }
    }

    /* True when the frame `pa` just unmapped at `va` must stay allocated. */
    pub fn holds(&mut self, va: u64, pa: PhysAddr) -> bool {
        let pa = PhysAddr::new(pa.as_u64() & !0xFFF);
        for w in self.windows.iter_mut() {
            let idx = (va.wrapping_sub(w.base) / 4096) as usize;
            if va >= w.base && w.frames.get(idx) == Some(&pa) {
                if w.orphan.is_some() {
                    w.unmapped.push(pa);
                }
                return true;
            }
        }
        self.own.holds(pa) || self.kept.binary_search_by_key(&pa.as_u64(), |f| f.as_u64()).is_ok()
    }

    /* Frames the project really unmapped go to the registry, freed once no
     * other process maps them; one whose PTE stayed is kept for good. */
    pub fn settle(self) {
        settle(self.windows, self.own);
    }
}
