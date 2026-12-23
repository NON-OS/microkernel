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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Section {
    Proofs,
    System,
    Window,
    Licenses,
}

// The order of the rail. The painter and the click router both walk this
// slice, so the rail can never draw an entry the hit test does not know
// about. What this boot proved comes first: it is what the window is for.
pub const SECTIONS: [Section; 4] =
    [Section::Proofs, Section::System, Section::Window, Section::Licenses];

impl Section {
    pub fn nav_label(self) -> &'static [u8] {
        match self {
            Section::Proofs => b"Proofs",
            Section::System => b"System",
            Section::Window => b"This window",
            Section::Licenses => b"Licenses",
        }
    }
    pub fn index(self) -> usize {
        SECTIONS.iter().position(|s| *s == self).unwrap_or(0)
    }
}
