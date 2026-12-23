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

//! Taking a finished wallet off this computer. The person proves they can
//! bring it back first, by its words, its backup's password or its key; it
//! is refused while anything of it is unsettled; what does not come back is
//! named; and one long hold does it.

use alloc::string::String;
use zeroize::Zeroize;

pub mod act;
pub mod press;
pub mod prove;
pub mod unsettled;
pub mod wipe;

/// The screen between its presses.
#[derive(Default)]
pub struct Remove {
    /// The words or the key being typed, never drawn.
    pub typed: String,
    pub said: Option<&'static str>,
    /// The backup's password is asked for on the backup screen.
    pub checking: bool,
    /// The person showed they can bring this wallet back.
    pub proved: bool,
    /// They held once knowing what could not be checked: these.
    pub accepted: Option<alloc::vec::Vec<&'static str>>,
}

impl Remove {
    /// As new, and nothing typed left in memory.
    pub fn wipe(&mut self) {
        self.typed.zeroize();
        *self = Self::default();
    }
}

impl Drop for Remove {
    fn drop(&mut self) {
        self.typed.zeroize();
    }
}
