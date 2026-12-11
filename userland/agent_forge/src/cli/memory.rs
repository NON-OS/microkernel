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

//! The memory free on the machine the forge runs on, read once: what
//! Linux and the Linux personality of NONOS report as `MemAvailable`.

use std::fs;
use std::sync::OnceLock;

/// `MemAvailable` of a /proc/meminfo text, in MiB.
pub fn available_mib(meminfo: &str) -> Option<u64> {
    let line = meminfo.lines().find_map(|l| l.strip_prefix("MemAvailable:"))?;
    let kb: u64 = line.trim().strip_suffix("kB")?.trim().parse().ok()?;
    Some(kb / 1024)
}

/// The memory free when the forge first asked, in MiB. Asked once, so a
/// run chooses one class however its own models then fill the memory.
pub fn free_mib() -> Result<u64, String> {
    static FREE: OnceLock<Result<u64, String>> = OnceLock::new();
    FREE.get_or_init(|| {
        let text =
            fs::read_to_string("/proc/meminfo").map_err(|e| format!("/proc/meminfo: {e}"))?;
        available_mib(&text).ok_or("/proc/meminfo has no MemAvailable line".to_string())
    })
    .clone()
}
