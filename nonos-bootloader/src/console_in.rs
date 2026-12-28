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

//! A key from the firmware console input, ConIn: the console splitter that
//! merges every keyboard and serial terminal the firmware drives.
//!
//! The loader read keys through an EXCLUSIVE open of the first handle that
//! carries text input. Where that handle is a device and not the splitter,
//! the open makes the firmware stop the console splitter on that device
//! (UEFI OpenProtocol), and the device is lost to ConIn for the rest of the
//! boot. Reading ConIn needs no open at all.

use uefi::proto::console::text::Key;

/// The next key waiting on ConIn, if any; never waits.
pub fn read_key() -> Option<Key> {
    let mut table = uefi_services::system_table();
    // SAFETY: uefi_services keeps the system table the loader was started
    // with, valid until ExitBootServices; the loader reads no key after it.
    let st = unsafe { table.as_mut() };
    st.stdin().read_key().ok().flatten()
}
