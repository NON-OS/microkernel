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
//! The rules the agent loop is held to, as plain functions of what they
//! decide on, so the code that runs is the code the Lean proofs are about
//! (verification/extraction/sweep/agent_rules includes these files as they are):
//!
//! - no task is given a folder that is, holds or lies inside a sealed test;
//! - a write the box allows is still refused when its path is a sealed test
//!   or lies inside one, whatever folders the task was given;
//! - a change merges only when every sealed test it binds passed (each one
//!   its task proves, and each one that passed before it) and a reviewer
//!   approved it. Nothing else, the test of a tester included, takes part;
//! - an attempt that repeats a failed change from the same base is a repeat,
//!   and the loop guard ends a task at its second;
//! - a rewind puts back exactly the base of the attempt, for a cause the run shows.
//!
//! Written with indices and loops only, which the extraction lowers.

mod guard;
mod merge;
mod write;

pub use guard::{loop_ended, repeats, rewind_allowed, same, LOOP_LIMIT};
pub use merge::{bound_green, may_merge};
pub use write::{folder_clear, under, under_any, write_allowed};
