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

//! Whether boot drives a console UART at all. A NONOS loader also starts
//! Apple machines, where nothing answers at the virt PL011 and a write there
//! stops the core, so under a loader only a UART the tree named is driven.
//! Pure, so the host proofs hold it.

/// Drive the UART when the device tree named one, or when no loader handed
/// over and the virt PL011 is the board QEMU gives. A named UART counts even
/// when it is the virt PL011 field for field: QEMU virt under the loader
/// names exactly that one, and comparing against the default dropped every
/// kernel line there.
pub(super) fn drives_console(uart_named: bool, loader_handoff: bool) -> bool {
    uart_named || !loader_handoff
}
