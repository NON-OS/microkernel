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
//! (vfs errmsg), but for a drive pulled out, and for a start that keeps
//! nothing, said whole, as a person reads it.

/// What a keep on a start that keeps nothing is told, as Files tells it.
pub const SHUT: &[u8] =
    b"Keeping is shut: this computer was started so that nothing is kept after power off";

/// The line for a keep refused with the vfs client's `why`, on a start that
/// keeps (`keeps`, None when the kernel would not say).
pub fn refused(why: &str, keeps: Option<bool>) -> &[u8] {
    match (why, keeps) {
        ("drive removed", _) => b"The drive was removed; the file was not saved",
        ("access denied", Some(false)) => SHUT,
        _ => why.as_bytes(),
    }
}
