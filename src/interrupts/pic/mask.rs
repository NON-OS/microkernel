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

//! 8259 PIC masking: `set_mask` writes the combined mask of both PICs.

use x86_64::instructions::port::Port;

use super::ports::{MASTER_DATA, SLAVE_DATA};

pub fn set_mask(master: u8, slave: u8) {
    // SAFETY: Direct hardware access to set IRQ masks.
    unsafe {
        Port::<u8>::new(MASTER_DATA).write(master);
        Port::<u8>::new(SLAVE_DATA).write(slave);
    }
}
