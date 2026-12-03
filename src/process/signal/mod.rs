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

//! Signal numbers, for exit codes only. A process the kernel ends, by a
//! fault, by MkKill or for an undeclared system call, exits with 128 plus
//! the number its cause maps to (arch/trap/contract/signal.rs for faults).
//! The kernel delivers no signals: no handler, no pending set, no queue.
//! Programs that want POSIX signals get them from their own libc, as the
//! Linux personality gives them to its guests.

pub mod constants;

pub use constants::*;
