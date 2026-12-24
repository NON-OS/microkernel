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

//! A line a screen reader reads aloud, on the held log: the words a toast
//! says as it goes up (`state::toast::spoken`). Nothing is written while no
//! reader holds the log.

use nonos_libc::slice::debug_held::debug_line_if_held;

pub fn speak(line: &[u8]) {
    let _ = debug_line_if_held(line);
}
