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

//! Whether the kernel can run where the core executes code. The stage stops
//! on one that cannot; it is refused here, before anyone restarts for it.

use crate::compose::Refusal;
use crate::exec_window::EXEC_WINDOW;
use crate::kernel_load::{read, Layout, BLOCK};

/// Whether the kernel fits an `EXEC_WINDOW` that starts with a stage of
/// `stage_len` bytes, wherever iBoot puts the two against a 2 MiB block. The
/// upper bound the core names is its last 4 KiB page, which the stage leaves.
pub fn fits_window(layout: &Layout, stage_len: u64) -> bool {
    let need = stage_len
        .checked_add(BLOCK - 1)
        .and_then(|n| n.checked_add(layout.virt_min & (BLOCK - 1)))
        .and_then(|n| n.checked_add(layout.footprint));
    need.is_some_and(|n| n <= EXEC_WINDOW - 0x1000)
}

/// Refuse a kernel the stage could not place behind its own `stage_len` bytes.
pub fn runs(kernel: &[u8], stage_len: u64) -> Result<(), Refusal> {
    let layout = read(kernel).map_err(Refusal::Unplaceable)?;
    fits_window(&layout, stage_len).then_some(()).ok_or(Refusal::PastWindow)
}
