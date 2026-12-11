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
//! the area holds state the next switch-in must load.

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
            saved: Saved { svcr: 0, fpsr: 0 },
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
}
