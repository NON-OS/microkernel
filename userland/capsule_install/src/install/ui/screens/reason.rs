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

//! What the disk crates say in the middle of a sentence and in ASCII, for a
//! serial console, as a screen says it. Only for their own words: the name,
//! the serial or a partition name of a disk is shown as the disk has it.

use alloc::string::String;

use nonos_brand::screen::facts::capital;

/// `why` with the name of the system as the logo has it. The name of a
/// partition, `NONOS-DATA`, stays as it is on the disk.
pub fn renamed(why: &str) -> String {
    why.replace("NONOS ", "NØNOS ")
}

/// The same, as a sentence of its own.
pub fn reason(why: &str) -> String {
    renamed(&capital(why))
}
