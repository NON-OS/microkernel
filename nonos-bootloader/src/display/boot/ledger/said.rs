// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! A check's value in words where the loader found numbers.

use crate::display::text::Text;

/// The version line: the kernel's rollback index and the floor it is held
/// to, under it when it is lower, and whether that floor is the disk's alone.
pub fn version_seen(index: u64, floor: u64, disk: bool) -> Text {
    let seen = Text::new().dec(index);
    let seen = seen.push(if index < floor { b", under floor " } else { b", floor " });
    seen.dec(floor).push(if disk { b", disk only" } else { b"" })
}
