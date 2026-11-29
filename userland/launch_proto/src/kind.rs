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

//! What an entry is, and the one it describes.

use crate::read::WireError;

/// What an entry opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An app of the desktop's own (Calculator, Files, ...).
    App = 1,
    /// A command-line tool, which runs in a Terminal.
    Tool = 2,
    /// An app installed from the store, opened once its consent is given.
    Installed = 3,
}

impl Kind {
    pub(crate) fn from_byte(b: u8) -> Result<Kind, WireError> {
        match b {
            1 => Ok(Kind::App),
            2 => Ok(Kind::Tool),
            3 => Ok(Kind::Installed),
            _ => Err(WireError::Kind),
        }
    }
}

/// One launchable thing: its kind, whether a window of it is open, and the
/// label to ask for it by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry<'a> {
    pub kind: Kind,
    pub open: bool,
    pub label: &'a [u8],
}
