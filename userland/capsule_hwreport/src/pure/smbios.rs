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

//! The line of the firmware from the boot log: the one `[SMBIOS] ` of capsule_acpi
//! line (userland/capsule_acpi/src/smbios.rs). Only a line the log ended
//! with a newline is taken, and the last one when the capsule wrote it
//! more than once, as a restarted capsule does.

pub const PREFIX: &[u8] = b"[SMBIOS] ";

pub fn line(tail: &[u8]) -> Option<&[u8]> {
    let whole = match tail.iter().rposition(|b| *b == b'\n') {
        Some(end) => &tail[..end],
        None => return None,
    };
    whole.split(|b| *b == b'\n').filter(|l| l.starts_with(PREFIX)).next_back()
}
