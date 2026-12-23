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

//! The rules on authority that a window with no special right can test on the
//! live kernel while the person watches.
//!
//! A check earns its place only if it can fail: a green line over something
//! that could never be red says nothing.

pub mod held_by;
mod own_mask;
mod procs;
mod scan;
mod table;
mod table_read;
mod types;

pub(crate) use procs::{each, live_count, name_of};
pub use scan::live;
pub use types::{Check, Verdict};
