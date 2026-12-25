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

//! Which requests a drain counts against its batch, pure. A damage commit
//! from a program already drawn whole this frame (state/flood.rs) is
//! answered without drawing, so it is passed, not counted: a flood ahead
//! of another program's request in the inbox is passed in the same frame,
//! where counted it held every request behind it a batch a frame.

/// Whether a request is passed: a damage commit (`commit`) from a program
/// whose commits are `dropping` this frame.
pub const fn passes(commit: bool, dropping: bool) -> bool {
    commit && dropping
}
