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
use nonos_libc::{slice::into::pio_read_into, mk_pio_write};
pub fn read(grant: u64, offset: usize, width: u8) -> u32 {
    let mut value = 0u32;
    if pio_read_into(grant, offset as u16, width, &mut value) < 0 {
        return 0;
    }
    value
}
/// A refused write has nowhere to go, as a refused read answers zero.
pub fn write(grant: u64, offset: usize, width: u8, value: u32) {
    let _ = mk_pio_write(grant, offset as u16, width, value);
}
