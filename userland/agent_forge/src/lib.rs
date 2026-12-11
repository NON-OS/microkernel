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

//! The agents that build a project from its sealed tests, offline: `engine`
//! reaches the models, `tree` and `jail` are the worktree and the box it is
//! held in, `check` runs tests, `agents` is what each role is told and how
//! its answer is read, and `forge` runs the whole of it, recording each step
//! as an NTGE event.

pub mod agents;
pub mod bench;
pub mod check;
pub mod cli;
pub mod engine;
pub mod forge;
pub mod jail;
pub mod nevl;
pub mod purse;
pub mod receipt;
pub mod tree;
