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

//! What a focus grant names (focus_grant.rs): a running process, by its
//! thread group and the moment it started, or an instance not started yet,
//! by its app's name; and whether a process name is that app or a numbered
//! instance of it.

use super::asker::NAME_MAX;

/// What a grant names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// A running process: its thread group and the moment it started, so a
    /// later process given the same pid does not match.
    Running { group: u32, started_ms: u64 },
    /// An instance not started yet: the name of the app, which the kernel gives the
    /// instance (or the name and a number, `app.terminal.2`), and which must
    /// start after the grant.
    Starting { name: [u8; NAME_MAX], len: u8 },
}

impl Target {
    /// The instance named `name`; None for an empty name or one too long.
    pub fn starting(name: &[u8]) -> Option<Target> {
        if name.is_empty() || name.len() > NAME_MAX {
            return None;
        }
        let mut buf = [0u8; NAME_MAX];
        buf[..name.len()].copy_from_slice(name);
        Some(Target::Starting { name: buf, len: name.len() as u8 })
    }
}

/// `name` is `base` or a numbered instance of it.
pub(super) fn is_instance(name: &[u8], base: &[u8]) -> bool {
    match name.strip_prefix(base) {
        Some([]) => true,
        Some([b'.', digits @ ..]) => !digits.is_empty() && digits.iter().all(u8::is_ascii_digit),
        _ => false,
    }
}
