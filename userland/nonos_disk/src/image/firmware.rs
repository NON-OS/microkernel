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

//! The firmware package the running medium carried: the Wi-Fi and Bluetooth
//! files and their licence, laid on the installed disk at the place the
//! loader reads them from (`nonos-bootloader/src/entry/firmware_package.rs`),
//! so a machine that had them from the stick keeps them once installed.

/// The package's files in the slots the loader hands them over in, the
/// licence last.
pub const FIRMWARE_NAMES: [&str; 9] = [
    "WIFI_MT7961_patch_mcu_1_2_hdr.bin",
    "WIFI_RAM_CODE_MT7961_1.bin",
    "WIFI_MT7961_patch_mcu_1a_2_hdr.bin",
    "WIFI_RAM_CODE_MT7961_1a.bin",
    "WIFI_MT7922_patch_mcu_1_1_hdr.bin",
    "WIFI_RAM_CODE_MT7922_1.bin",
    "BT_RAM_CODE_MT7961_1_2_hdr.bin",
    "BT_RAM_CODE_MT7922_1_1_hdr.bin",
    "LICENCE.mediatek",
];

/// One file of the package, by the name it has on the medium.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirmwareFile<'a> {
    pub name: &'a str,
    pub data: &'a [u8],
}
