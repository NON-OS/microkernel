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

//! Who may hand the keyring the kept release roots and read them back to
//! write: the shell alone, which keeps them on disk beside the lock record.

use nonos_lock::roots_wire::OPS;

const SHELL: &[u8] = b"desktop_shell";

/// Whether `sender_pid` may ask roots operation `op`; false for any other.
pub fn roots_may_ask(op: u16, sender_pid: u32, owner_of: impl Fn(&[u8]) -> Option<u32>) -> bool {
    OPS.contains(&op) && sender_pid != 0 && owner_of(SHELL) == Some(sender_pid)
}
