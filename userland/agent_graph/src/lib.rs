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

//! The task graph of abi/task_graph.md. `text` reads a `nonos-taskgraph 1`
//! file into a `Graph`, refusing what the ABI refuses with the line; `encode`
//! and `hash` give its one meaning and the names receipts use; `boxed` is the
//! box each task runs in; `state` the moves a task may make; `event` the NTGE
//! records; `replay` the fold of a graph and its records into where the
//! project stands.

#![no_std]

extern crate alloc;

pub mod boxed;
pub mod encode;
pub mod event;
pub mod graph;
pub mod hash;
pub mod limits;
pub mod replay;
pub mod rules;
pub mod state;
pub mod text;

pub use graph::{Allowance, Graph, Role, Seal, Task, Unit, PROJECT};
pub use text::{parse, Error};
