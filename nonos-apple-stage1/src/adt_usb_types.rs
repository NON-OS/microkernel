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

//! What a USB-C port of the M5 looks like in the tree (the tree of macOS
//! 26.7.3, docs/hardware/apple-m5-j813-adt.tsv and docs/apple/usb-ports.md),
//! and why one is not taken (adt_usb.rs).

use crate::adt::AdtError;

/// The PHY and the controller of each port.
pub const NODES: [(&str, &str); 2] =
    [("/arm-io/atc-phy0", "/arm-io/usb-drd0"), ("/arm-io/atc-phy1", "/arm-io/usb-drd1")];

/// The windows of the PHY of port 0, by index.
pub const PHY: [(u64, u64); 4] = [
    (0x4_02a9_0000, 0x4000),
    (0x4_0280_0000, 0x4000),
    (0x4_0300_0000, 0x5_8000),
    (0x4_0000_0000, 0x100_0000),
];
/// The first windows of its controller.
pub const DRD: [(u64, u64); 6] = [
    (0x4_0228_0000, 0x1_1800),
    (0x4_0220_0000, 0x4000),
    (0x4_0228_c000, 0x5800),
    (0x4_02a8_4000, 0x4000),
    (0x4_0280_0000, 0x4000),
    (0x4_02a8_0000, 0x4000),
];
/// How far the windows of port 1 are from those of port 0.
pub const NEXT_PORT: u64 = 0x800_0000;
/// The windows of the controller after those. Three of its lists are for
/// them, and the copy of the tree on file is cut before they are.
pub const REST: usize = 3;

/// The lists the PHY is not started without, and those of the controller,
/// any of which may be missing.
pub const PHY_LISTS: [&str; 2] = ["tunable_USB2PHY_DFLT", "tunable_USB2PHY_HOST"];
pub const DRD_LISTS: [&str; 11] = [
    "tunable_BULK_FABRIC_DEFAULT",
    "tunable_PIPE_HANDLER_DEFAULT",
    "tunable_PIPE_HANDLER_HOST",
    "tunable_PWR_CTRL_DEFAULT",
    "tunable_DRD_USB31_GBL_DEFAULT",
    "tunable_DRD_USB31_GBL_HOST",
    "tunable_DRD_CIO_REGS_DEFAULT",
    "tunable_DRD_USB31_DBG_DEFAULT",
    "tunable_DRD_USB31_CFG_HOST",
    "tunable_LINK_REGS_DEFAULT",
    "tunable_AUSBC_DEBUG_DEFAULT",
];
/// Bytes of one entry of a list, and of the longest list taken.
pub const ENTRY: usize = 12;
pub const LIST_MAX: usize = 256 * ENTRY;

/// A port as known, with what the tree on file does not say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Port {
    pub rest: [(u64, u64); REST],
    /// How many of the lists the tree has.
    pub lists: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsbError {
    /// One node is missing, or is not that of a t8142.
    Kind,
    Adt(AdtError),
    /// This window, the controller after the PHY, is missing, elsewhere, or
    /// of another length.
    Window(usize),
    /// This list, the controller after the PHY, is too long or not whole
    /// entries, or the PHY has it not.
    List(usize),
}
