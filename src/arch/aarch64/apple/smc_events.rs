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

//! Which notifications of the SMC say that the battery or the charger
//! changed. The words are those of AsahiLinux/linux at 8488d50bbc52,
//! drivers/power/supply/macsmc-power.c, which calls its reading of them
//! predicted: 0x710101xx, 0x7106xxxx and 0x7113xxxx the charger and its
//! ports, 0x71020000 a low battery. None has been seen from the M5, and the
//! SMC sends none until the flag NTAP is written (drivers/mfd/macsmc.c),
//! which nothing here does; the poll goes on without them. Pure.

pub const fn battery_changed(word: u32) -> bool {
    matches!(
        (word >> 16, (word >> 8) & 0xff, word & 0xff),
        (0x7101, 0x01, _) | (0x7106 | 0x7113, _, _) | (0x7102, 0, 0)
    )
}
