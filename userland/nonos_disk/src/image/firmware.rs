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

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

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

/// What the running medium gave for one slot of the package.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FirmwareSlot<'a> {
    Read(&'a [u8]),
    /// Not on the medium, or empty.
    Absent,
    /// There, and refused or cut short: the errno the read ended on.
    Unread(i64),
}

/// The files to carry from the slots in `FIRMWARE_NAMES` order, and a line
/// for serial for each the installed disk goes without. The files go only
/// with their licence, and a licence goes only with files; a slot missing
/// or unread is said and never stops the install.
pub fn firmware_to_carry<'a>(
    slots: &[FirmwareSlot<'a>; 9],
) -> (Vec<FirmwareFile<'a>>, Vec<String>) {
    if slots.iter().all(|s| matches!(s, FirmwareSlot::Absent | FirmwareSlot::Read([]))) {
        return (Vec::new(), alloc::vec![String::from(NONE)]);
    }
    let mut lines = Vec::new();
    let mut files = Vec::new();
    for (name, slot) in FIRMWARE_NAMES.iter().zip(slots.iter()) {
        match slot {
            FirmwareSlot::Read(data) if !data.is_empty() => files.push(FirmwareFile { name, data }),
            FirmwareSlot::Unread(errno) => lines.push(format!(
                "[INSTALL] firmware: {name} could not be read (errno {errno}); the installed disk goes without it"
            )),
            _ => lines.push(format!(
                "[INSTALL] firmware: {name} is not on this medium; the installed disk goes without it"
            )),
        }
    }
    let licence = FIRMWARE_NAMES[FIRMWARE_NAMES.len() - 1];
    let has_licence = files.iter().any(|f| f.name == licence);
    if !has_licence || files.len() == 1 {
        lines.push(String::from(if has_licence { LICENCE_ALONE } else { NO_LICENCE }));
        return (Vec::new(), lines);
    }
    lines.push(format!("[INSTALL] firmware: {} files carried to the installed disk", files.len()));
    (files, lines)
}

const NONE: &str =
    "[INSTALL] firmware: this medium carries no firmware package; the installed disk goes without it";
const NO_LICENCE: &str =
    "[INSTALL] firmware: the package goes only with its licence; the installed disk goes without it";
const LICENCE_ALONE: &str =
    "[INSTALL] firmware: the licence came with no files; the installed disk goes without the package";

/// What serial says when the package was read but the boot partition would
/// not hold it.
pub const FIRMWARE_LEFT_OUT: &str =
    "[INSTALL] firmware: the package does not fit the boot partition; the installed disk goes without it";
