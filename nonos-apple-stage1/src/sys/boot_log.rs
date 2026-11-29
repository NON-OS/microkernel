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
//! The kernel's boot log font, mounted where its own paths expect it.

#[path = "../../../src/sys/boot_log/font/mod.rs"]
pub mod font;

/// The 8 by 16 bitmap for `ch`, as the kernel draws it.
pub fn glyph(ch: u8) -> [u8; 16] {
    font::get_char_bitmap(ch)
}
