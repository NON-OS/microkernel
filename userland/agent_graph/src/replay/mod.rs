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

//! Replay: the state of a project is a pure fold of its graph and its
//! records. Each record is applied only if the move it claims is one the ABI
//! allows from where the project stands, so a log that replays is a log in
//! which no red change merged and no task ran before the approval.

mod project;
mod run;
mod status;
mod task;
mod usage;

pub use project::Project;
pub use run::{Run, Tested};
pub use status::{Refusal, Status};
