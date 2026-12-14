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

//! The box the programs of a task run in on the host: the namespaces of the kernel
//! do what `linux --box` does on NØNOS. The worktree is at /tmp/wt, read-only
//! but for the folders of the task; nothing else of the run, and no network, is
//! in reach.

mod cap;
mod host;
mod output;
mod script;

pub use cap::{make, Group, MAX_TASKS};
pub use host::{run, Boxed, Ran};
