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

//! What a launch came to.

use crate::read::WireError;

/// What the launch came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Asked of the system: a window is on its way.
    Opened = 1,
    /// It was open: its window is brought forward, restored if minimised.
    Raised = 2,
    /// An installed app: the shell's consent prompt is on the screen.
    AwaitingConsent = 3,
    /// Nothing opened; the words say why.
    Refused = 4,
}

impl Status {
    pub(crate) fn from_byte(b: u8) -> Result<Status, WireError> {
        match b {
            1 => Ok(Status::Opened),
            2 => Ok(Status::Raised),
            3 => Ok(Status::AwaitingConsent),
            4 => Ok(Status::Refused),
            _ => Err(WireError::Status),
        }
    }
}
