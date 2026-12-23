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

//! The doorbells of an I/O queue pair, at the controller's stride.

use crate::constants::REG_DOORBELL_BASE;

// NVMe places queue y's submission tail doorbell at 0x1000 + (2y) * (4 << DSTRD)
// and its completion head doorbell one stride further on. `stride` is
// CAP.DSTRD, which cap_dstrd keeps to four bits.

pub(crate) const fn sq_tail_doorbell(qid: u16, stride: u8) -> u32 {
    REG_DOORBELL_BASE + (2 * qid as u32) * (4u32 << stride)
}

pub(crate) const fn cq_head_doorbell(qid: u16, stride: u8) -> u32 {
    REG_DOORBELL_BASE + (2 * qid as u32 + 1) * (4u32 << stride)
}
