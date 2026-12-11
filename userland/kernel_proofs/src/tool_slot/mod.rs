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

//! The one slot of a tool is not held for ever by the program that started it
//! (NKA-2026-139): the rule of the kernel, included by path, and the glue that
//! applies it at a run, a stdin write and read, and an exit.

#[path = "../../../../src/userspace/tool_capsules/runs_rule.rs"]
pub mod rule;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod glue_tests;
