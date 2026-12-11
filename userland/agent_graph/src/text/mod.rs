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

//! The `nonos-taskgraph 1` reader: `line` takes each line into a `Draft`,
//! `finish` and `check` refuse what the whole file gets wrong, and only then
//! is there a `Graph`.

mod check;
mod cover;
mod cycle;
mod draft;
mod error;
mod finish;
mod line;
mod read;
mod words;

pub use error::Error;
pub use read::parse;
