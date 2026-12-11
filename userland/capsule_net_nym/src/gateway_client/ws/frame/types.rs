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

//! `FrameKind` and the parsed `Frame`: kind, payload length and bytes consumed.

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FrameKind {
    Binary,
    Text,
    Close,
    Ping,
    Pong,
    /// A data frame longer than the buffer it was to be copied into. Its
    /// length is known, so it can be stepped over.
    Oversized,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Frame {
    pub kind: FrameKind,
    pub len: usize,
    pub consumed: usize,
}
