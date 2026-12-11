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

//! The ways writing the report file ends without it, each in words with
//! what the file store answered.

use alloc::format;
use alloc::string::String;

use crate::pure::save::{HOME, MAX_N};

pub enum SaveFailed {
    /// Every name up to MAX_N is taken.
    Full,
    /// The store would not take the file.
    Write(&'static str),
}

impl SaveFailed {
    pub fn message(&self) -> String {
        let home = core::str::from_utf8(HOME).unwrap_or("the home directory");
        match self {
            SaveFailed::Full => format!("{home} holds every hwreport name up to {MAX_N}"),
            SaveFailed::Write(e) => format!("the file store would not take the file ({e})"),
        }
    }
}
