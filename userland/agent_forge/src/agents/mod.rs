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

//! The four roles: what each is told, and how its answer is read.

mod blocks;
mod close;
mod coder;
mod edits;
mod lang;
mod patch;
mod planner;
mod reviewer;
mod shift;
mod spec;
mod tester;
mod unified;
mod verdict;
mod view;
mod written;

pub use close::{close, mends, repeated, AGAIN, MEND, TESTS_FAILED, WHOLE};
pub use coder::{coder, titled, CoderBrief};
pub use edits::{edits, Edit};
pub use lang::Lang;
pub use patch::{hunkless, patched, patches, Patch};
pub use planner::planner;
pub use reviewer::{reviewer, second, SECOND, WHICH};
pub use spec::spec_writer;
pub use tester::tester;
pub use verdict::{approves, blames, verdict};
pub use written::{without_written, written};
