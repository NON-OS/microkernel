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

//! The ground of the window's chrome over a see-through body.

use nonos_toolkit::theme::derive::with_alpha;

/// The window's chrome, `chrome`, as see-through as the body's ground `body`,
/// so the title bar, the header and the footer are one sheet with it.
pub fn chrome_ground(body: u32, chrome: u32) -> u32 {
    with_alpha(chrome, (body >> 24) as u8)
}
