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

//! The made /dev tree: device names with Linux numbers and the /proc/self/fd links.

/*
 * /dev: the names a Linux program finds there, with the numbers of Linux, and
 * the links into /proc/self/fd. The devices themselves, null, zero, full,
 * random and urandom, are descriptors file/dev.rs answers.
 *
 * The console of a guest is a stream, as a pipe is, so /dev/tty answers ENXIO,
 * which is what Linux answers a process with no controlling terminal,
 * unless its session has a pseudo-terminal: /dev/ptmx and /dev/pts/N are
 those of * linux::pty, which opens them before they reach here. /dev/shm is the private directory of the family in
 * the store, and is not made here.
 */

mod number;
mod tree;

pub use number::{at, rdev};
pub use tree::{node, Dev};
