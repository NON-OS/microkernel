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

//! What the sections beside Proofs say, as plain lines: a label, a value and
//! nothing else. Built from the reads in `data`, drawn by `ui::sheet`.

mod licenses;
mod system;
mod system_text;
mod window;

use alloc::string::String;
use alloc::vec::Vec;

use super::section::Section;
use super::state::State;

pub use window::window;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    /// A number, an address or a name of the machine, in the mono face.
    Value,
    /// A check that held in this boot, in the ink of what is proven.
    Pass,
    /// Something that needs a look.
    Problem,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub label: String,
    pub value: String,
    pub kind: Kind,
}

/// Lines under one caption; the first group of a sheet has none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub caption: &'static str,
    pub rows: Vec<Row>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sheet {
    pub title: &'static str,
    /// A sentence under the title, when the lines need one.
    pub note: String,
    pub groups: Vec<Group>,
    /// A text shown whole at the foot, line by line.
    pub text: &'static str,
}

pub fn row(label: impl Into<String>, value: impl Into<String>, kind: Kind) -> Row {
    Row { label: label.into(), value: value.into(), kind }
}

/// Bytes as text; every table here is ASCII or the name of the system.
pub fn words(bytes: &[u8]) -> &str {
    core::str::from_utf8(bytes).unwrap_or("")
}

/// The sheet of the open section, or `None` for Proofs, which draws itself.
pub fn open(state: &State) -> Option<Sheet> {
    match state.section {
        Section::Proofs => None,
        Section::System => Some(system::system(state.dma_warning, state.disk_warning)),
        Section::Window => Some(window(state.admission_now(), state.held)),
        Section::Licenses => Some(licenses::licenses()),
    }
}
