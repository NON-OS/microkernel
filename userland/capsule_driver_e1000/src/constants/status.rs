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

//! Bits in the control, status, receive and transmit control registers,
//! and the descriptor status bits the rings read.

pub const CTRL_LRST: u32 = 1 << 3;
pub const CTRL_ASDE: u32 = 1 << 5;
pub const CTRL_SLU: u32 = 1 << 6;
pub const CTRL_FRCSPD: u32 = 1 << 11;
pub const CTRL_FRCDPLX: u32 = 1 << 12;
pub const CTRL_RST: u32 = 1 << 26;

pub const STATUS_FD: u32 = 1 << 0;
pub const STATUS_LU: u32 = 1 << 1;
pub const STATUS_SPEED_SHIFT: u32 = 6;
pub const STATUS_SPEED_MASK: u32 = 0x3 << STATUS_SPEED_SHIFT;
/// What every register of a card no longer on the bus reads: a read the
/// PCIe link has nowhere to send completes as all ones.
pub const STATUS_GONE: u32 = u32::MAX;

/// The link as STATUS shows it: up only on a card still there with LU set,
/// so a card pulled out, whose all ones has LU set, reads down.
pub const fn link_up(status: u32) -> bool {
    status != STATUS_GONE && status & STATUS_LU != 0
}

pub const RCTL_EN: u32 = 1 << 1;
pub const RCTL_BAM: u32 = 1 << 15;
pub const RCTL_BSIZE_2048: u32 = 0;
pub const RCTL_SECRC: u32 = 1 << 26;

pub const TCTL_EN: u32 = 1 << 1;
pub const TCTL_PSP: u32 = 1 << 3;
pub const TCTL_CT_SHIFT: u32 = 4;
pub const TCTL_COLD_SHIFT: u32 = 12;
pub const TCTL_CT_DEFAULT: u32 = 0x10 << TCTL_CT_SHIFT;
pub const TCTL_COLD_FULL_DUPLEX: u32 = 0x40 << TCTL_COLD_SHIFT;

pub const RAH_AV: u32 = 1 << 31;
