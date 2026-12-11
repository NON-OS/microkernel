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
//! Whose words a notice is. Any capsule that holds IPC may send the shell a
//! notice, and its text was shown bare, as if the shell had said it
//! (NKA-2026-107). It is now shown under the name of the sender as the kernel
//! process table names its pid, or under the pid when the table does not.

use alloc::vec::Vec;

use nonos_libc::ProcStatEntry;

/// `text` with `sender` name before it.
pub(super) fn attributed(sender: u32, text: &[u8]) -> Vec<u8> {
    let entry = super::launch_children::table().into_iter().find(|e| e.pid == sender);
    named(sender, entry.as_ref(), text)
}

/// The name of `entry`, or of the pid it was not found under, a colon and
/// `text`.
pub(super) fn named(sender: u32, entry: Option<&ProcStatEntry>, text: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len() + 32);
    match entry {
        Some(e) => out.extend_from_slice(&e.name[..(e.name_len as usize).min(e.name.len())]),
        None => out.extend_from_slice(alloc::format!("pid {sender}").as_bytes()),
    }
    out.extend_from_slice(b": ");
    out.extend_from_slice(text);
    out
}
