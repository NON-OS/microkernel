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

use crate::palette as p;

/* The NØNOS palette, named for what each colour does on a screen. */
/// The plain ground, where the art could not be made.
pub const BACKDROP: u32 = p::INK;
pub const ACCENT: u32 = p::CYAN;
pub const FG: u32 = p::TEXT;
pub const HINT: u32 = p::TEXT_2;
/// A step not reached, and a row that cannot be chosen.
pub const DIM: u32 = p::TEXT_3;
/// A refusal or a warning, and nothing else.
pub const REFUSED: u32 = p::WARN;
/// The selected row, and the text on it.
pub const BAR: u32 = p::CYAN;
pub const ON_BAR: u32 = p::INK;
pub const RULE: u32 = p::HILITE;
