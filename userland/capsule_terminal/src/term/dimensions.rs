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

pub const COLS: usize = 96;
/// The longest command line the shell takes. Wider than any screen: a
/// command wraps on screen, it is not cut off.
pub const LINE_MAX: usize = 1024;
/// History lines each tab keeps.
pub const SCROLLBACK_ROWS: usize = 3000;
/// The most each tab's history may hold, in bytes, before its oldest lines
/// go. A character takes a 20-byte cell, so lines of up to 23 characters
/// keep all 3000 rows, of 40 about 1800, of the screen's width about 800;
/// 3000 wrapped lines at the widest held 19.7 MB, more than the whole heap.
/// With this, twenty tabs full of them fit (TERMINAL_HEAP in main.rs).
pub const SCROLLBACK_BYTES: usize = 1536 * 1024;
pub const VISIBLE_ROWS: usize = 40;
pub const HISTORY_DEPTH: usize = 32;
pub const MIN_FONT_SCALE: u32 = 1;
pub const MAX_FONT_SCALE: u32 = 6;
