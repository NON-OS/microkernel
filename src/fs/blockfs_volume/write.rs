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

//! Volume `write`: under the write lock, checks the import guard and
//! replaces the file at `path` with `data`.

use super::error::VolumeError;
use super::state::VOLUME;
use crate::fs::blockfs;

pub fn write(path: &[u8], data: &[u8]) -> Result<(), VolumeError> {
    let mut guard = VOLUME.write();
    let state = guard.as_mut().ok_or(VolumeError::NotMounted)?;
    super::import_guard::guard(&state.key, &state.mount, path, "write")?;
    blockfs::write_path(&state.key, &mut state.mount, path, data).map_err(VolumeError::BlockFs)
}
