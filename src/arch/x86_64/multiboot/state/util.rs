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

//! `format_bytes`: renders a byte count as whole GB, MB, KB or B for the
//! init log line.

extern crate alloc;

use alloc::string::String;

pub(super) fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        alloc::format!("{} GB", bytes / GB)
    } else if bytes >= MB {
        alloc::format!("{} MB", bytes / MB)
    } else if bytes >= KB {
        alloc::format!("{} KB", bytes / KB)
    } else {
        alloc::format!("{} B", bytes)
    }
}
