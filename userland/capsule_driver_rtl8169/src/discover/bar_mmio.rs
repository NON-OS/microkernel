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

//! The first memory BAR a device record names.

use nonos_libc::{DeviceRecord, BAR_KIND_MMIO};

pub fn first_mmio_bar(r: &DeviceRecord) -> Option<(u8, u64)> {
    for i in 0..core::cmp::min(r.bar_count as usize, r.bars.len()) {
        let bar = r.bars[i];
        if bar.kind == BAR_KIND_MMIO && bar.size >= 0x100 {
            return Some((i as u8, bar.size));
        }
    }
    None
}
