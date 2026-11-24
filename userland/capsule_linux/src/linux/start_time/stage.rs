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

//! The stages of a launch, each a slot in start_time's table, in the order
//! the start line says them (line.rs).

/// The program's bytes are in hand.
pub const READ: usize = 0;
/// The family's first network grant was answered by a front (net/grant).
pub const GRANT: usize = 1;
/// GTK's preparation is over, run or not.
pub const PREP: usize = 2;
/// The kernel made its guest: the family exists.
pub const FAMILY: usize = 3;
/// The program proved itself (start_guest::start).
pub const PROVED: usize = 4;
/// The program and its interpreter are in the guest's memory.
pub const LOADED: usize = 5;
/// The guest was let run.
pub const RUNNING: usize = 6;
/// The latest file the family mapped executable, a library most often.
pub const LIBS: usize = 7;
/// The first write to the run's standard output or error.
pub const OUT: usize = 8;
/// The first stream asked for outside the family.
pub const CONNECT: usize = 9;
/// The first byte such a stream brought in.
pub const BYTE: usize = 10;
/// How many stages there are, in the order the line says them.
pub const STAGES: usize = 11;
