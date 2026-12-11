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

//! One page of the table, and the forms the table writes them in.

/// Where a name is listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Text,
    System,
    Network,
    Session,
    Filter,
    Control,
}

pub struct Page {
    pub name: &'static [u8],
    pub group: Group,
    /// One line: what it does.
    pub summary: &'static [u8],
    /// How it is written; one form a line.
    pub usage: &'static [&'static [u8]],
    /// What it does, in lines of at most 76 columns.
    pub body: &'static [&'static [u8]],
    /// Lines to try.
    pub examples: &'static [&'static [u8]],
    /// Another name for the same command, if it has one.
    pub also: Option<&'static [u8]>,
}

pub(super) const fn page(
    name: &'static [u8],
    group: Group,
    summary: &'static [u8],
    usage: &'static [&'static [u8]],
    body: &'static [&'static [u8]],
    examples: &'static [&'static [u8]],
) -> Page {
    Page { name, group, summary, usage, body, examples, also: None }
}

pub(super) const fn twin(mut p: Page, also: &'static [u8]) -> Page {
    p.also = Some(also);
    p
}
