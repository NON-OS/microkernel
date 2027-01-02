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

//! At which part of the description of MTP its reading stopped (mtp.rs): a
//! refusal says what was wrong and not where, and only the log can tell.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Nodes,
    Mailbox,
    Config,
    Data,
    Fifo,
    Stream,
    Asc,
}

impl Part {
    pub const fn words(self) -> &'static str {
        match self {
            Part::Nodes => "its nodes: one is missing, there twice or out of form",
            Part::Mailbox => "the window of its mailbox",
            Part::Config => "the config window of its DockChannel",
            Part::Data => "the data window of its DockChannel",
            Part::Fifo => "the size of its FIFO",
            Part::Stream => "its DART stream, which is one and the same on its nodes",
            Part::Asc => "the window that starts its CPU",
        }
    }
}
