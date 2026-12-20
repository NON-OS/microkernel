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

//! The volume I/O scope on the host: one caller at a time by the test lock,
//! so the scope admits every request and its guard holds nothing.

use crate::hardware::block_device::BlockDeviceError;

pub struct VolumeScope;

pub(in crate::fs) fn volume_scope() -> Result<VolumeScope, BlockDeviceError> {
    Ok(VolumeScope)
}
