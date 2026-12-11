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
//! The workers of the engine: threads that wait for a job, take its chunks one
//! at a time with the thread that posted it, and say when they are done.
//! Nothing here makes a system call; the host supplies how a thread sleeps
//! on a word and wakes those sleeping on it (`Park`), so the proofs run the
//! same code on host threads.
//!
//! One job runs at a time. A worker takes part in every job: the poster
//! counts them all out and waits until each has finished touching it, so
//! the job borrowed closure and buffer outlive every use.

mod post;
mod state;
mod work;

pub use state::{Crew, Park};
