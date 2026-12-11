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

//! Track the first key that requests the next paint. The runner can drain
//! several input events before it draws their shared frame.

/// Start timing only when no key is pending and this key-down requests a
/// repaint. Other events preserve the pending time until the paint.
pub fn timed_from(was: i64, now: i64, key_down: bool, repaint: bool) -> i64 {
    if was == 0 && key_down && repaint {
        now
    } else {
        was
    }
}
