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

//! The tools partition an installer writes (adr/0024): the bundles of the
//! stick, read through the checked calls of the running kernel, copied to
//! the target with their chunk hashes, read back, and the list last.

mod answer;
mod check;
mod clear;
mod copy;
mod error;
mod gate;
mod gate_text;
mod kernel;
mod landed;
mod list;
mod phase;
mod place;
#[cfg(test)]
mod place_tests;
mod plan;
mod source;
mod stream;

pub use answer::{list_answer, read_answer, ReadAnswer, EAGAIN};
pub(crate) use clear::clear_list;
pub use copy::ToolsCopy;
pub use error::ToolsError;
pub use gate::{tools_gate, ToolsFacts, ToolsRefusal};
pub use kernel::is_running_kernel;
#[cfg(test)]
pub(crate) use landed::copy_at;
pub use phase::ToolsProgress;
pub use plan::{Bundle, ToolsPlan};
pub use source::{Listed, ToolsSource, LISTED_LEN};
