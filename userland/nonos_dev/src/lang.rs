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

//! The languages `nonos dev` builds an app in: each names the template it
//! starts from and how its program is made on this machine.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Rust,
    C,
    Go,
    Python,
}

impl Language {
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "rust" => Some(Language::Rust),
            "c" => Some(Language::C),
            "go" => Some(Language::Go),
            "python" => Some(Language::Python),
            _ => None,
        }
    }

    /// The word a manifest names it by.
    pub fn word(self) -> &'static str {
        match self {
            Language::Rust => "rust",
            Language::C => "c",
            Language::Go => "go",
            Language::Python => "python",
        }
    }
}
