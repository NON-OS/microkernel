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

//! Lay out everything the boot ROM reads, as Linux v6.12
//! `iwl_pcie_ctxt_info_gen3_init` and `iwl_pcie_init_fw_sec` do: each firmware
//! section copied into its own block, the image loader, the peripheral
//! scratch (control flags, free ring address, the three image maps) and the
//! context info (scratch, info page, status word, command and completion
//! rings with their sizes). The receive and command rings are initialised
//! here too; the device is told nothing until the kick.

use alloc::vec::Vec;

use super::cmdq::CmdQueue;
use super::plan::{plan_firmware, CTXT_INFO, IML, PAGE, PRPH_SCRATCH, RB_STTS, RX_FREE};
use super::prph_scratch::flags::{CTRL_IMR_DEBUG_EN, CTRL_MTR_FORMAT, CTRL_MTR_MODE};
use super::region::{zero, Region};
use super::rxq::RxQueue;
use super::{DramImage, FwLayout, PrphScratch, CTXT_INFO_GEN3_SIZE, PRPH_SCRATCH_SIZE};
pub use context::*;
pub use parts::{Board, Memory};
pub use sections::place;
use sections::section_lens;

mod context;
mod parts;
mod sections;

/// Why the memory could not be laid out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LayoutError {
    /// A section is empty or too large, or the regions are not the planned ones.
    Plan,
    /// More than 64 sections in one image map.
    TooManySections,
    /// A region refused a write (shorter than planned).
    Write,
}

/// The firmware regions to request: the sizes [`plan_firmware`] gives for
/// the sections in LMAC, UMAC, paging order.
pub fn firmware_region_sizes(fw: &FwLayout<'_>) -> Option<Vec<usize>> {
    plan_firmware(&section_lens(fw)).map(|p| p.regions)
}

/// Write everything into `mem` and initialise both queues.
pub fn lay_out<R: Region + ?Sized>(
    mem: &Memory<'_, R>,
    fw: &FwLayout<'_>,
    iml: &[u8],
    board: &Board,
    rxq: &mut RxQueue,
    cmdq: &mut CmdQueue,
) -> Result<(), LayoutError> {
    let (ctrl, rbs) = (mem.ctrl, mem.rbs);
    let placed = place(mem, fw)?;
    let (umac, lmac, virt) = placed.maps();

    if !zero(ctrl, CTXT_INFO, RB_STTS + PAGE) || !ctrl.write(IML, iml) {
        return Err(LayoutError::Write);
    }
    if !rxq.init(ctrl, rbs) || !cmdq.init(ctrl) {
        return Err(LayoutError::Write);
    }

    let mut flags = CTRL_MTR_MODE | CTRL_MTR_FORMAT;
    if board.imr_enabled {
        flags |= CTRL_IMR_DEBUG_EN;
    }
    let scratch = PrphScratch {
        mac_id: board.hw_rev as u16,
        version: 0,
        control_flags: flags,
        control_flags_ext: 0,
        pnvm_base: 0,
        pnvm_size: 0,
        reduce_power_base: 0,
        reduce_power_size: 0,
        free_rbd_addr: ctrl.dev() + RX_FREE as u64,
        dram: DramImage { umac, lmac, virt },
    };
    let mut buf = [0u8; PRPH_SCRATCH_SIZE];
    if !scratch.write(&mut buf) {
        return Err(LayoutError::TooManySections);
    }
    if !ctrl.write(PRPH_SCRATCH, &buf) {
        return Err(LayoutError::Write);
    }

    let info = context_info(ctrl.dev());
    let mut ci = [0u8; CTXT_INFO_GEN3_SIZE];
    if !info.write(&mut ci) || !ctrl.write(CTXT_INFO, &ci) {
        return Err(LayoutError::Write);
    }
    Ok(())
}
