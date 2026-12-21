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

//! The context info the boot ROM reads first: where the peripheral info and
//! scratch are, the index arrays, and the command and completion rings with
//! their sizes, all inside the control region at `base`.

use super::super::plan::{
    CMD_RING, CMD_TFDS, PAGE, PRPH_INFO, PRPH_SCRATCH, RB_STTS, RX_RING, RX_USED,
};
use super::super::prph_scratch::PRPH_SCRATCH_REPORTED;
use super::super::CtxtInfoGen3;

/// `TFD_QUEUE_CB_SIZE` and `RX_QUEUE_CB_SIZE`: ring sizes as the log2 the
/// context info carries.
pub const MTR_SIZE: u16 = CMD_RING.trailing_zeros() as u16 - 3;
pub const MCR_SIZE: u16 = RX_RING.trailing_zeros() as u16;

/// The context info for a control region whose device address is `base`.
pub(super) fn context_info(base: u64) -> CtxtInfoGen3 {
    CtxtInfoGen3 {
        prph_info_base: base + PRPH_INFO as u64,
        prph_scratch_base: base + PRPH_SCRATCH as u64,
        prph_scratch_size: PRPH_SCRATCH_REPORTED as u32,
        cr_head_idx_arr_base: base + RB_STTS as u64,
        tr_tail_idx_arr_base: base + (PRPH_INFO + PAGE / 2) as u64,
        cr_tail_idx_arr_base: base + (PRPH_INFO + 3 * PAGE / 4) as u64,
        tr_idx_arr_size: 0,
        cr_idx_arr_size: 0,
        mtr_base: base + CMD_TFDS as u64,
        mcr_base: base + RX_USED as u64,
        mtr_size: MTR_SIZE,
        mcr_size: MCR_SIZE,
    }
}
