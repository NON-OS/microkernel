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

//! What `nox keep` says when the keep did not land: the vfs client's reason
//! (vfs errmsg), but for a drive pulled out, said whole, as a person reads it.

/// The line for a keep refused with the vfs client's `why`.
pub fn refused(why: &str) -> &[u8] {
    match why {
        "drive removed" => b"the drive was removed; the file was not saved",
        _ => why.as_bytes(),
    }
}
