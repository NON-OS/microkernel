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

//! The workbench's decisions, as pure functions with no kernel dependency:
//! the kernel calls them, a host proof runs them, and the extraction lowers
//! them to Lean for the refinement against `formal/Formal/Workbench.lean`.

pub mod answer;
pub mod caps;
pub mod host;
pub mod label;
pub mod mark;
pub mod record;
pub mod send;
pub mod trailer;
