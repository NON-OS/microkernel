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

//! An inbox name as `&str`, for the IPC paths that compare it with or copy it
//! into a `String` endpoint name.

use super::inbox_name::InboxName;

impl InboxName {
    pub fn as_str(&self) -> &str {
        // The bytes came from a &str and are never edited afterwards, so they
        // are still UTF-8. from_utf8 is checked rather than assumed: on the
        // IPC path routing nothing costs less than an unsafe block that has
        // to stay right forever.
        core::str::from_utf8(self.as_bytes()).unwrap_or("")
    }
}
