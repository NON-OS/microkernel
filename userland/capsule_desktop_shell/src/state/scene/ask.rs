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

//! Whether the shell takes a scene request (OP_SCENE), and what it asks:
//! only a Terminal window on this desktop may ask, as for a launch by name
//! (server/handlers/launch_by_name/may_ask.rs), and only a line that reads.
//! Pure: the handler says who sent it.

use super::parse::{parse, Refusal, Scene};

/// Why a scene request was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The sender is not a Terminal with a window on this desktop.
    NotTerminal,
    /// The line does not read, for the reason given.
    Line(Refusal),
}

/// The request `line` asks, sent by a Terminal window when `from_terminal`.
/// The sender is looked at first, so no one else learns how a line reads.
pub fn ask(from_terminal: bool, line: &[u8]) -> Result<Scene<'_>, Refused> {
    if !from_terminal {
        return Err(Refused::NotTerminal);
    }
    parse(line).map_err(Refused::Line)
}
