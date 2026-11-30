// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! EFI_LOAD_OPTION, the value of a Boot#### variable (UEFI 2.10, 3.1.3):
//! Attributes (u32), FilePathListLength (u16), a NUL-terminated UCS-2
//! description, the device path list, then optional data, all little
//! endian. Pure, so the host proofs mount this file as it is.

use alloc::vec::Vec;

/// LOAD_OPTION_ACTIVE: firmware may boot the option.
pub const LOAD_OPTION_ACTIVE: u32 = 0x0000_0001;

/// "NØNOS", the description of the loader's own entry, as UCS-2.
pub const DESCRIPTION: [u16; 5] = [0x004E, 0x00D8, 0x004E, 0x004F, 0x0053];

/// An active option named `description` that boots `path`, a complete
/// device path ending in its End node, with no optional data. `None` when
/// the path does not fit the u16 length field.
pub fn encode(description: &[u16], path: &[u8]) -> Option<Vec<u8>> {
    let path_len = u16::try_from(path.len()).ok()?;
    let mut out = Vec::with_capacity(6 + (description.len() + 1) * 2 + path.len());
    out.extend_from_slice(&LOAD_OPTION_ACTIVE.to_le_bytes());
    out.extend_from_slice(&path_len.to_le_bytes());
    for unit in description.iter().chain(&[0]) {
        out.extend_from_slice(&unit.to_le_bytes());
    }
    out.extend_from_slice(path);
    Some(out)
}

/// The device path list of an option, or `None` when the bytes are not a
/// well-formed option: too short, no terminated description, or a list
/// longer than what follows it.
pub fn file_path_list(option: &[u8]) -> Option<&[u8]> {
    let path_len = usize::from(u16::from_le_bytes(option.get(4..6)?.try_into().ok()?));
    let mut at = 6;
    loop {
        let unit = option.get(at..at + 2)?;
        at += 2;
        if unit == [0, 0] {
            break;
        }
    }
    option.get(at..at + path_len)
}
