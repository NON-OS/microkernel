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

//! The rules a backup password meets before anything is derived from it.

/// The fewest characters a backup password has.
pub const MIN_CHARS: usize = 12;

/// Why a password is not taken, or None when it is.
pub fn refused(password: &str, again: &str) -> Option<&'static str> {
    if password.chars().count() < MIN_CHARS {
        return Some("The password needs at least 12 characters.");
    }
    if password != again {
        return Some("The two passwords are not the same.");
    }
    None
}
