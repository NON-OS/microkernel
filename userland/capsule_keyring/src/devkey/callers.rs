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
//! Who may ask the developer key ops: a Terminal, and nothing else. The
//! sender pid is the one the kernel stamps on the message, and a name
//! belongs to it only when the registry says so now; a name is bound at
//! spawn to the capsule whose signed manifest holds that namespace.

pub const TERMINALS: [&[u8]; 4] =
    [b"app.terminal", b"app.terminal.1", b"app.terminal.2", b"app.terminal.3"];

/// The Terminal name `sender_pid` serves, or None; pid 0 is never one.
pub fn terminal_of(
    sender_pid: u32,
    owner_of: impl Fn(&[u8]) -> Option<u32>,
) -> Option<&'static [u8]> {
    if sender_pid == 0 {
        return None;
    }
    TERMINALS.iter().copied().find(|name| owner_of(name) == Some(sender_pid))
}
