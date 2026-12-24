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

pub const E_OK: u16 = 0;
pub const E_INVAL: u16 = 22;
pub const E_BAD_LEN: u16 = 90;
pub const E_NOT_FOUND: u16 = 91;
pub const E_WRONG_KIND: u16 = 92;
pub const E_ACCES: u16 = 93;
/// A kept setting asked for before the restore has put it back: no answer
/// yet, rather than a default that would pass for the kept value.
pub const E_NOT_READY: u16 = 94;
/// The kernel refused the value of a setting it keeps too: the setting
/// stays as it was.
pub const E_REFUSED: u16 = 95;
