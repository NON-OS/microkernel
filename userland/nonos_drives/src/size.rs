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

//! A drive's size as its box says it: decimal units, as makers count them,
//! so a 16 GB stick reads "16 GB" and not "14.9 GiB".

use alloc::format;
use alloc::string::String;

/// `bytes` in the largest unit that leaves at least 1, with one decimal
/// below 10 of it and none above: "512 MB", "7.8 GB", "16 GB", "1 TB".
pub fn size_text(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["bytes", "KB", "MB", "GB", "TB"];
    let mut unit = 0;
    let mut whole = 1u64;
    while unit + 1 < UNITS.len() && bytes / (whole * 1000) >= 1 {
        whole *= 1000;
        unit += 1;
    }
    if unit == 0 {
        return format!("{bytes} bytes");
    }
    // Tenths, rounded to the nearest.
    let tenths = (bytes as u128 * 10 + whole as u128 / 2) / whole as u128;
    if tenths < 100 && !tenths.is_multiple_of(10) {
        format!("{}.{} {}", tenths / 10, tenths % 10, UNITS[unit])
    } else {
        format!("{} {}", (tenths + 5) / 10, UNITS[unit])
    }
}
