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

//! Whether the shell asks the keyring again to let go of the keys it opened
//! at the last unlock (OP_LOCK_SHUT): while the screen still covers and the
//! keyring has not said so. Once the screen is open again, a right check has
//! opened them anew, and a late shut would take them from under the person.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shut {
    /// Ask now.
    Ask,
    /// Not asked again: the screen is open.
    Drop,
    /// Nothing is due.
    Idle,
}

pub fn shut_step(due: bool, covers: bool) -> Shut {
    match (due, covers) {
        (true, true) => Shut::Ask,
        (true, false) => Shut::Drop,
        (false, _) => Shut::Idle,
    }
}
