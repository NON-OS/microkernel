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

//! Whether a USB stick can be addressed in 512-byte sectors.

/// Its driver serves blocks of 1, 2 or 4 KiB as 512-byte sectors and tells
/// any other length as it is, so such a stick is passed over by name.
pub(super) fn sectors_fit() -> bool {
    match crate::hardware::usb_msc_capsule::geometry() {
        Ok((_, block_len)) if block_len != 512 => {
            crate::log::warn!(
                "[BLOCK] USB mass-storage device uses {}-byte blocks; only 512 is addressed, not used",
                block_len
            );
            false
        }
        _ => true,
    }
}
