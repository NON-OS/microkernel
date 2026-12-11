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

//! The autonomy benchmark: every project of a benchmark folder run with no
//! help, each shipped package graded again on its own against all its
//! sealed tests, and the share that shipped green reported.

mod grade;
mod pack;
mod report;
mod suite;
mod verify;

pub use grade::{grade, tokens};
pub use pack::{pack, Pack};
pub use report::{summary, Entry};
pub use suite::{projects, BenchProject};
pub use verify::verify;
