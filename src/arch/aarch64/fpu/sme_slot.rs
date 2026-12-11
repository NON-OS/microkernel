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

//! The SME state of a task between runs. The save area is taken on the task
//! first SME use, sized for the longest vector `SMCR_LEN_M5` can grant
//! (64 bytes, so `AREA` bytes with ZT0), 16-aligned, and freed with the
//! task. `open` says SME is open on this CPU for this task; `live` says
//! the area holds state the next switch-in must load. A thread redirect
//! (adr/0002-thread-redirect.md) moves the area out to its held context
//! and back (`give`, `take_back`), so neither path allocates or frees.

use alloc::boxed::Box;
use alloc::vec;

use super::sme_layout::{Saved, SmeLayout};

/// The area at a 64-byte SVL with ZT0: 32 Z, 16 P, ZA and ZT0.
pub(super) const AREA: usize = 32 * 64 + 16 * 8 + 64 * 64 + 64;

pub struct SmeSlot {
    area: Option<Box<[u128]>>,
    pub layout: Option<SmeLayout>,
    pub saved: Saved,
    pub open: bool,
    pub live: bool,
    /// TPIDR2_EL0 while the task is off the CPU (sme_tpidr2.rs).
    pub tpidr2: u64,
}

impl SmeSlot {
    pub const fn zeroed() -> Self {
        SmeSlot {
            area: None,
            layout: None,
            saved: Saved { svcr: 0, fpsr: 0, fpcr: 0 },
            open: false,
            live: false,
            tpidr2: 0,
        }
    }

    /// The area, taken on first use: AREA bytes, 16-aligned.
    pub fn area(&mut self) -> *mut u8 {
        self.area
            .get_or_insert_with(|| vec![0u128; AREA / 16].into_boxed_slice())
            .as_mut_ptr()
            .cast()
    }

    /// At the delivery of a redirect, once `out` has stored the state and shut
    /// SME: the area, what it holds and TPIDR2_EL0 move into `held`. The
    /// slot gets whatever area `held` had, which is never loaded (`live` is
    /// false), so the first SME use of a handler finds an area and nothing is
    /// freed on the tick.
    pub fn give(&mut self, held: &mut SmeHeld) {
        core::mem::swap(&mut self.area, &mut held.area);
        held.saved = self.saved;
        held.live = core::mem::take(&mut self.live);
        held.tpidr2 = core::mem::take(&mut self.tpidr2);
    }

    /// At the resume of the redirect, once the SME of the handler is shut: the
    /// thread area and state come back, and the area of the handler, if it grew
    /// one, waits in `held` until the thread ends or the next delivery.
    pub fn take_back(&mut self, held: &mut SmeHeld) {
        core::mem::swap(&mut self.area, &mut held.area);
        self.saved = held.saved;
        self.live = core::mem::take(&mut held.live);
        self.tpidr2 = core::mem::take(&mut held.tpidr2);
    }
}

/// The SME state of a redirected thread while its handler runs: the area Box
/// moved out of its slot, what `out` saved, whether it is to be loaded, and
/// its TPIDR2_EL0.
pub struct SmeHeld {
    area: Option<Box<[u128]>>,
    pub saved: Saved,
    pub live: bool,
    pub tpidr2: u64,
}

impl SmeHeld {
    pub const fn empty() -> Self {
        SmeHeld { area: None, saved: Saved { svcr: 0, fpsr: 0, fpcr: 0 }, live: false, tpidr2: 0 }
    }
}
