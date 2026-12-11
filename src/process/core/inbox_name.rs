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

//! The reply inbox name of a process, stored inline in its control block.
//!
//! The bytes live in the process control block: reading them costs nothing on
//! `redirect_reply`, which runs on every IPC send, and they end with the
//! process, so a name loaded at runtime never outlives the process it names.
//! The `&str` view is `inbox_name_str.rs`, kept apart so this file holds no
//! string value and extracts whole.

/// Longer than any endpoint this system names. The longest in the tree is
/// `endpoint.app.process_manager.2.reply` at 36 bytes; the cap is set well
/// above that so a longer name is refused rather than silently cut, because a
/// truncated inbox name would route replies to the wrong reader.
pub const MAX_INBOX_NAME: usize = 64;

#[derive(Clone, Copy)]
pub struct InboxName {
    bytes: [u8; MAX_INBOX_NAME],
    len: u8,
}

impl InboxName {
    /// `None` when the name does not fit, which the caller treats as a failed
    /// spawn rather than shortening it.
    pub fn new(name: &str) -> Option<Self> {
        let src = name.as_bytes();
        if src.is_empty() || src.len() > MAX_INBOX_NAME {
            return None;
        }
        let mut bytes = [0u8; MAX_INBOX_NAME];
        bytes[..src.len()].copy_from_slice(src);
        Some(InboxName { bytes, len: src.len() as u8 })
    }

    /// The bytes of the name, exactly as `new` took them.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len as usize]
    }
}
