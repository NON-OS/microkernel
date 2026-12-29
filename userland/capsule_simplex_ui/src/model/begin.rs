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

//! The ways to begin a chat, shown as rows in the right pane while no chat is
//! open, where a message field would stand: a press on a row does what its
//! key does (ui/hit.rs). Without a chat there is no one to write to, so the
//! pane shows no message field; a line begun with `/` is a command and is
//! shown as one.

use super::focus::Key;
use super::state::Model;

/// One way to begin: what the row says, the key it is also on, and the key
/// a press gives.
pub struct Way {
    pub says: &'static str,
    pub keys: &'static str,
    pub key: Key,
}

pub const WAYS: [Way; 3] = [
    Way { says: "Invite someone with a one-time link", keys: "Ctrl+N", key: Key::Invite },
    Way { says: "Show your address, for anyone to connect", keys: "Ctrl+D", key: Key::Address },
    Way { says: "Paste a link someone gave you", keys: "Ctrl+L", key: Key::Connect },
];

/// The hint of the line while it holds a command and no chat is open.
pub const COMMAND_HINT: &str = "command";

impl Model {
    /// No chat is open and the line holds no command: the pane shows the ways
    /// to begin and no field.
    pub fn begins(&self) -> bool {
        self.current().is_none() && !self.compose.starts_with('/')
    }
}
