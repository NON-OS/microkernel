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

//! The platform NVM (PNVM): per-SKU radio configuration an AX210-family GF
//! radio's firmware reads after ALIVE, when the ALIVE notification names a
//! non-zero SKU. Linux v6.12 `fw/pnvm.c`: the file is a TLV stream of SKU
//! sections; the section whose `IWL_UCODE_TLV_PNVM_SKU` matches the SKU and
//! whose `IWL_UCODE_TLV_HW_TYPE` matches this MAC and RF carries the payload
//! chunks (`IWL_UCODE_TLV_SEC_RT`). The firmware runs with fragmented PNVM
//! (`IWL_UCODE_TLV_CAPA_FRAGMENTED_PNVM_IMG`, set in every bundled AX210 image),
//! so `iwl_pcie_load_payloads_segments` places each chunk in its own DMA block
//! and a descriptor array of their addresses, and the peripheral scratch's
//! `pnvm_cfg` takes the array's address and the chunks' total size before the
//! doorbell. Parsing is pure and every offset is checked; the layout writes
//! only into the region it is given.

use alloc::vec::Vec;

mod parse;
mod place;

pub use parse::*;
pub use place::*;

/// `IPC_DRAM_MAP_ENTRY_NUM_MAX`: the descriptor array's entries.
pub const MAX_CHUNKS: usize = 64;
/// The descriptor array: one little-endian u64 address per entry.
pub const DESC_LEN: usize = MAX_CHUNKS * 8;

/// The section of a PNVM file this adapter runs.
#[derive(Debug, PartialEq, Eq)]
pub struct Pnvm<'a> {
    pub chunks: Vec<&'a [u8]>,
    pub version: u32,
}
