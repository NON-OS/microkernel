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

//! The sealed test: what the person approved, held by its digest.

use alloc::string::String;

/// The sealed test of a run: its file name, its text, and its digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sealed {
    pub path: String,
    pub text: String,
    pub digest: [u8; 32],
}

impl Sealed {
    pub fn new(path: &str, text: &str) -> Sealed {
        Sealed { path: path.into(), text: text.into(), digest: nonos_hash::sha256(text.as_bytes()) }
    }

    /// Whether `path` names the sealed test, however it is spelled: a path
    /// the agent may never write.
    pub fn is(&self, path: &str) -> bool {
        normal(path) == normal(&self.path)
    }
}

/// A path without leading `./` or `/` and with no empty parts.
pub fn normal(path: &str) -> String {
    let parts: alloc::vec::Vec<&str> =
        path.split('/').filter(|p| !p.is_empty() && *p != ".").collect();
    parts.join("/")
}
