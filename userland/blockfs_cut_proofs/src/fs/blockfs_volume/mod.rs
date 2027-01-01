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

//! The end of an import as the kernel volume makes it: the stream sealed and
//! read back, its record, then its name. The kernel files, mounted; the
//! volume lock and the error type, which name the rest of the kernel, are
//! doubles.

pub mod error;
#[path = "../../../../../src/fs/blockfs_volume/hex.rs"]
mod hex;
pub mod import_feed;
#[path = "../../../../../src/fs/blockfs_volume/import_record.rs"]
mod import_record;
pub mod state;

/// The record kept for `name`, as a begin reads it.
pub fn recorded(name: &[u8], want: &[u8; 32]) -> Result<Option<u64>, error::VolumeError> {
    import_record::recorded(name, want)
}
