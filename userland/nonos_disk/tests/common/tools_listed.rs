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

//! What the kernel of an updated disk serves from its tools partition.
//! Mounted beside `mem_disk` and `tools_served`.

use crate::mem_disk::MemDisk;
use crate::tools_served;
use nonos_disk::Installed;
use nonos_toolchain_bundle::Record;

/// The names the kernel would serve from the tools partition of `disk`
/// with `records` baked in, or none when it refuses the list.
pub fn served(disk: &MemDisk, found: &Installed, records: &[Record]) -> Vec<String> {
    let tools = found.layout.tools.expect("a tools partition");
    tools_served::served(disk, tools.first, tools.sectors, records).unwrap_or_default()
}

/// Whether the first sector of the list of `disk` is zero.
pub fn unlisted(disk: &MemDisk, found: &Installed) -> bool {
    let tools = found.layout.tools.expect("a tools partition");
    disk.read_sectors(tools.first, 1).iter().all(|&b| b == 0)
}
