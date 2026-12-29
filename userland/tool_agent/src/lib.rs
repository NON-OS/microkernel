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

//! `agent "<goal>"` from the Terminal: the agent loop of agent_run with its
//! ports filled on NONOS. The planner writes a sealed test for each task and
//! shows them, nothing is coded before the person types yes, then each task is
//! written by the coder, run in the Linux box by the tester and read by the
//! reviewer, in the same waves of engine.tide when there are two. Every step is
//! printed as it happens and kept in the event log the City draws.
//!
//! The crate does what can be held on the host here: the words of the
//! command, the coder models in their order, the script the box runs and the
//! verdict it prints, the box as a test box, the printing, and the drive of a
//! whole goal. `main.rs` holds the calls of the kernel.

pub mod boxed;
pub mod drive;
pub mod models;
pub mod print;
pub mod script;
pub mod words;
