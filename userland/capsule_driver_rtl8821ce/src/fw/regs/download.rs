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

//! The registers around a firmware download: the queue mapping the
//! reserved-page path needs, the platform reset around a reload, and the
//! firmware-ready handshake.

use super::{CHECK_SUM_OK, DMEM_DW_OK, FW_DW_RDY, FW_INIT_RDY, IMEM_DW_OK};

// Download prologue and epilogue: the queue mapping the reserved-page path needs,
// the platform reset around a reload, and the firmware-ready handshake. From
// rtw88 `download_firmware_reg_backup`, `download_firmware_reset_platform`,
// `download_firmware_end_flow` and `download_firmware_validate` in `mac.c`.

/// `REG_TXDMA_PQ_MAP`; byte 1 sets the priority-queue mapping for download.
pub const REG_TXDMA_PQ_MAP: usize = 0x010C;
/// `RTW_DMA_MAPPING_HIGH << 6`: map the high queue to high priority in byte 1.
pub const DMA_MAPPING_HIGH_B1: u8 = 3 << 6;
/// `BIT_HCI_TXDMA_EN | BIT_TXDMA_EN`: the TX DMA enables set in `REG_CR` byte 0
/// so the beacon queue can move a staged page.
pub const CR_TXDMA_EN: u8 = (1 << 0) | (1 << 2);
/// `REG_H2CQ_CSR`: the host-to-card queue control, cleared full for download.
pub const REG_H2CQ_CSR: usize = 0x1330;
/// `BIT_H2CQ_FULL`.
pub const H2CQ_FULL: u32 = 1 << 31;
/// `REG_FIFOPAGE_INFO_1`: the high-priority-queue page count, 0x200 for download.
pub const REG_FIFOPAGE_INFO_1: usize = 0x0230;
/// The page count programmed into `REG_FIFOPAGE_INFO_1` during download.
pub const FIFOPAGE_INFO_1_DLFW: u16 = 0x0200;
/// `REG_RQPN_CTRL_2`: report-queue-page-number load control.
pub const REG_RQPN_CTRL_2: usize = 0x022C;
/// `BIT_LD_RQPN`: load the report-queue page numbers.
pub const LD_RQPN: u32 = 1 << 31;
/// `REG_BCN_CTRL`: beacon control; the beacon function is disabled for download.
pub const REG_BCN_CTRL: usize = 0x0550;
/// `BIT_EN_BCN_FUNCTION`: the beacon function enable, cleared for download.
pub const EN_BCN_FUNCTION: u8 = 1 << 3;
/// `BIT_DIS_TSF_UDT`: disable TSF update, set for download.
pub const DIS_TSF_UDT: u8 = 1 << 4;
/// `REG_TXDMA_STATUS`: cleared of the page-overflow flag to end download.
pub const REG_TXDMA_STATUS: usize = 0x0210;
/// `BTI_PAGE_OVF`: the page-overflow status bit.
pub const BTI_PAGE_OVF: u32 = 1 << 2;

/// `FW_READY_MASK`: the low 16 bits of `REG_MCUFW_CTRL` carry the ready state.
pub const FW_READY_MASK: u16 = 0xFFFF;
/// `FW_READY = FW_INIT_RDY | FW_DW_RDY | IMEM_DW_OK | DMEM_DW_OK | CHECK_SUM_OK`:
/// the value that reads back once the firmware has loaded and initialised.
pub const FW_READY: u16 = FW_INIT_RDY | FW_DW_RDY | IMEM_DW_OK | DMEM_DW_OK | CHECK_SUM_OK;
