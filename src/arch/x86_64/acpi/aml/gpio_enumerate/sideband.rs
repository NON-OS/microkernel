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

//! Intel PCH GPIO communities behind SBREG_BAR: port ids per `_HID`, each
//! community window, SBREG_BAR decoded from the BAR0 of the P2SB bridge,
//! and which `_HID`s name a GPIO controller the I2C driver knows a layout
//! for.

use crate::arch::x86_64::acpi::hid_id::{id_matches, is_static_gpio_controller};

/// Length of the register window of one community: 64 KiB, recalled: unverified.
const COMMUNITY_LEN: u64 = 0x1_0000;

// The GPIO communities' sideband port ids, in community order, for the
// PCHs whose firmware patches the windows into `_CRS` at run time. Recalled
// from the PCH datasheets' sideband port id tables (volume 2), which could
// not be read here: unverified. They are only ever read from: no pad is
// placed or written through them while no published layout exists.
const SPT: &[u8] = &[0xAF, 0xAE, 0xAC];
const CNP_LP: &[u8] = &[0x6E, 0x6D, 0x6A];
const COM_0145: &[u8] = &[0x6E, 0x6D, 0x6A, 0x69];
const ADP_S: &[u8] = &[0x6E, 0x6D, 0x6B, 0x6A, 0x69];

const TABLE: &[(&[u8], &[u8])] = &[
    (b"INT344B", SPT),
    (b"INT3451", SPT),
    (b"INT345D", SPT),
    (b"INT34BB", CNP_LP),
    (b"INT3455", COM_0145),
    (b"INT34C8", COM_0145),
    (b"INT34C5", COM_0145),
    (b"INTC1055", COM_0145),
    (b"INTC1057", COM_0145),
    (b"INTC1056", ADP_S),
    (b"INTC1085", ADP_S),
];

/// Sideband port ids of the communities of the PCH named by `hid`, empty
/// when it is not one whose windows live behind SBREG_BAR.
pub(super) fn community_pids(hid: &[u8; 8]) -> &'static [u8] {
    TABLE.iter().find(|(id, _)| id_matches(hid, id)).map_or(&[], |(_, pids)| pids)
}

/// True for every GPIO controller `_HID` the I2C driver knows a layout for:
/// one with a sideband entry here, or one whose window `_CRS` gives.
pub(crate) fn is_gpio_controller(hid: &[u8; 8]) -> bool {
    !community_pids(hid).is_empty() || is_static_gpio_controller(hid)
}

/// The window of a community: SBREG_BAR plus its port id in bits 23:16, which is
/// what firmware writes into `_CRS` for that community.
pub fn community_window(sbreg: u64, pid: u8) -> (u64, u64) {
    (sbreg + (u64::from(pid) << 16), COMMUNITY_LEN)
}

/// SBREG_BAR from the BAR0 dwords of the P2SB bridge: a 64-bit memory BAR when
/// its type bits read 10b (PCI 3.0, 6.2.5.1). All ones is a bridge that
/// stayed hidden, zero one firmware never placed.
pub fn sbreg_from_bar0(lo: u32, hi: u32) -> Option<u64> {
    if lo == u32::MAX || lo & 1 != 0 {
        return None;
    }
    let upper = if (lo >> 1) & 3 == 2 { u64::from(hi) << 32 } else { 0 };
    let base = upper | u64::from(lo & !0xF);
    (base != 0).then_some(base)
}
