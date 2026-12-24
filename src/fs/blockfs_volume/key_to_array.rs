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

//! `key_to_array`: turns keyring bytes into a 32-byte volume key in the
//! caller's buffer, refusing any other length with `BadKeyLength`.

use super::super::error::VolumeError;

pub(super) fn key_to_array(bytes: &[u8], key: &mut [u8; 32]) -> Result<(), VolumeError> {
    if bytes.len() != 32 {
        return Err(VolumeError::BadKeyLength);
    }
    key.copy_from_slice(bytes);
    Ok(())
}
