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

//! The NTGE v1 records of section 5: what happened, in order, each linked to
//! the one before it and the first to the graph.

mod body;
mod chain;
mod codes;
mod kind;
mod read;
mod record;

pub use chain::{read_log, Log};
pub use codes::{Spent, Verdict, What, Why};
pub use kind::Event;
pub use record::{Record, HEAD_LEN};
