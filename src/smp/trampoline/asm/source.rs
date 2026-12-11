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

//! The AP trampoline code: assembles the real, protected and long mode
//! stages and their tables from the `.S` sources with `global_asm!`.

use core::arch::global_asm;

global_asm!(
    concat!(
        include_str!("source/directives.S"),
        include_str!("source/real_mode.S"),
        include_str!("source/protected_mode.S"),
        include_str!("source/long_mode.S"),
        include_str!("source/tables.S"),
    ),
    options(att_syntax)
);
