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

//! The label of a thread: the name a program gives one of its own threads, for a
//! person reading a process list or a debugger. It is never a process name:
//! nothing looks a process up by it, it decides nothing, and no other
//! the code of the process reads it but its supervisors (syscall thread_name.rs).
//!
//! Pure, so the rule is checked on the code that runs.

/// The most bytes a label keeps, as Linux keeps fifteen and a NUL.
pub const LABEL_LEN: usize = 16;

/// A label as a thread holds it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ThreadLabel {
    pub bytes: [u8; LABEL_LEN],
    pub len: u8,
}

impl ThreadLabel {
    /// No label: what every thread starts with.
    pub const EMPTY: Self = Self { bytes: [0; LABEL_LEN], len: 0 };

    /// The bytes the label holds.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..usize::from(self.len).min(LABEL_LEN)]
    }
}

/// Why a label was refused.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refused {
    /// Not UTF-8.
    NotText,
    /// A control character, which would rewrite the line it is shown on.
    Control,
}

/// `name` as a label: UTF-8 with no control character, cut at the last
/// whole character that fits, as a longer name is cut and not refused.
/// `name` may itself be the front of a longer name, cut inside a character:
/// it reads to its last whole one.
pub fn label_of(name: &[u8]) -> Result<ThreadLabel, Refused> {
    let text = match core::str::from_utf8(name) {
        Ok(text) => text,
        Err(e) if e.error_len().is_none() => {
            core::str::from_utf8(&name[..e.valid_up_to()]).map_err(|_| Refused::NotText)?
        }
        Err(_) => return Err(Refused::NotText),
    };
    if text.chars().any(char::is_control) {
        return Err(Refused::Control);
    }
    let mut end = 0;
    for (at, c) in text.char_indices() {
        if at + c.len_utf8() > LABEL_LEN {
            break;
        }
        end = at + c.len_utf8();
    }
    let mut bytes = [0u8; LABEL_LEN];
    bytes[..end].copy_from_slice(&name[..end]);
    Ok(ThreadLabel { bytes, len: end as u8 })
}

/// Whether a caller may read the label of a thread: its own process (one thread
/// group), the supervisor that hosts it, or a caller that may already read
/// every field of every process. Readable by anyone, a label would be a
/// channel one process writes and another reads, around every IPC rule.
pub fn may_read(same_group: bool, hosts: bool, sees_all: bool) -> bool {
    same_group || hosts || sees_all
}
