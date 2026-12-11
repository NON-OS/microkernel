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

//! The bounds of section 2 of the ABI.

/// The most bytes a graph file may have.
pub const MAX_FILE: usize = 65536;
/// The most tasks; the index of a task is a `u16` and `0xFFFF` names the project.
pub const MAX_TASKS: usize = 512;
/// The most sealed tests.
pub const MAX_SEALS: usize = 256;
/// The most folders one task may write.
pub const MAX_WRITES: usize = 8;
/// The longest path or folder.
pub const MAX_PATH: usize = 200;
/// The longest project name.
pub const MAX_PROJECT: usize = 64;
/// The longest task id.
pub const MAX_ID: usize = 32;
/// The longest task title.
pub const MAX_TITLE: usize = 120;
/// The longest model name.
pub const MAX_MODEL: usize = 64;
/// The largest number a line may carry: what fits a signed 64-bit count.
pub const MAX_NUMBER: u64 = i64::MAX as u64;
