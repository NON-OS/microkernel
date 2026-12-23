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

//! What one row of a list says.

/// One row of a choice list.
#[derive(Clone, Copy, Default)]
pub struct Row<'a> {
    pub name: &'a [u8],
    /// Beside the name, at `Rows::middle`.
    pub about: &'a [u8],
    /// At the right edge.
    pub value: &'a [u8],
    /// Under the name: of the selected row, a shut one, or with `Rows::open`.
    pub help: &'a [u8],
    /// It cannot be chosen.
    pub shut: bool,
}
