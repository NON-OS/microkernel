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

//! The interrupt window a long masked walk over a range opens every
//! WINDOW_PAGES pages: MkMmap backing loop and the unmapping walk of MkMunmap.
//! A walk with none held this CPU interrupts off for its whole length, and
//! the stop of the power-off wipe, which this CPU takes only through such a
//! window, waited behind a capsule looping MkMunmap (NKA-2026-077).

/// Take the interrupts pending on this CPU, if it has them masked.
pub(super) fn take_pending_interrupts() {
    if crate::arch::cpu::interrupts_enabled() {
        return;
    }
    crate::arch::enable_interrupts();
    // On x86_64, STI keeps interrupts masked for one more instruction;
    // this pause is that instruction, so a pending interrupt is taken
    // after it, before the mask closes. A bare `sti; cli` would let
    // nothing in.
    core::hint::spin_loop();
    crate::arch::disable_interrupts();
}
