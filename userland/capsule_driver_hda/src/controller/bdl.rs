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

//! The buffer descriptor list: the ring's period size and count, and one
//! entry a period, each asking for an interrupt on completion.

pub const PERIOD_BYTES: u64 = 0x2000;
pub const N_PERIODS: usize = 4;
pub const RING_BYTES: u64 = PERIOD_BYTES * N_PERIODS as u64;
pub const BDL_IOC: u32 = 1;
/// The BDL itself, and each buffer it names, must start on a 128-byte
/// boundary (HDA 1.0a sections 3.3.37 and 3.6.2). The list sits at the start
/// of its page and every period is a multiple of 128 bytes from a page-aligned
/// ring, so both hold by construction.
pub const BDL_ALIGN: u64 = 128;
/// The DMA position buffer shares the BDL's page, 128-byte aligned as
/// DPLBASE requires, one 8-byte entry per stream descriptor.
pub const POSBUF_OFFSET: u64 = 0x800;
const _: () =
    assert!(PERIOD_BYTES.is_multiple_of(BDL_ALIGN) && POSBUF_OFFSET.is_multiple_of(BDL_ALIGN));

pub struct BdlEntry {
    pub addr: u64,
    pub len: u32,
    pub flags: u32,
}

pub fn build_bdl(ring_base: u64) -> [BdlEntry; N_PERIODS] {
    core::array::from_fn(|i| BdlEntry {
        addr: ring_base + i as u64 * PERIOD_BYTES,
        len: PERIOD_BYTES as u32,
        flags: BDL_IOC,
    })
}
