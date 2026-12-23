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

//! What the install ended with.

use alloc::string::String;

use nonos_disk::WriteError;

/// What the install ended with: the receipt's identifiers on success, the
/// error and where it happened otherwise.
pub struct Outcome {
    pub disk_guid: [u8; 36],
    pub partition_guid: [u8; 36],
    pub bytes_written: u64,
    pub bytes_verified: u64,
    /// Files in the new disk's store.
    pub store_files: usize,
    pub seconds: u64,
    pub error: Option<String>,
    /// The request the writer was on when it stopped, in its words, with
    /// the part of the disk it was writing.
    pub request: Option<String>,
    /// The driver status the writer's sink carried, when the stop was one.
    pub status: Option<i32>,
    /// What became of the toolchains, for the receipt of an install.
    pub toolchains: Option<String>,
    /// The error of the writer, for the advice that depends on which disk
    /// took the writes.
    pub stopped_by: Option<WriteError>,
    /// Whether any write reached the driver, one that failed included.
    pub sent: bool,
    /// An update stopped at the toolchains, before a write to the boot
    /// partition or the store: the disk starts as it did before.
    pub old_system: bool,
}
