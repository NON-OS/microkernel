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

//! One service a capsule may send to, as its manifest names it.

use super::constants::MAX_ENDPOINT_NAME_LEN;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeerName {
    pub name: [u8; MAX_ENDPOINT_NAME_LEN],
    pub name_len: u8,
}

impl PeerName {
    pub fn as_str(&self) -> &str {
        let n = self.name_len as usize;
        core::str::from_utf8(&self.name[..n]).unwrap_or("")
    }
}

/// The name as text, for a rule written over any list of names
/// (security::local_build::tool_peers).
impl AsRef<str> for PeerName {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
