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

//! `record_image`: exec record of the built image for /proc, the argv and environment
//! span on the stack, the path of the file it was read from, and the start time.

/*
 * What exec tells /proc about the image it built: the file, its name, and
 * where its arguments and environment lie.
 */

use alloc::vec::Vec;

use super::exe::{comm_of, record, Exe};

/*
 * `file` is the program read, every link to it followed: what it finds its
 * own folder by, whatever name it was started under. The strings of argv
 * run up from the first, then the environment, then `top`, as the stack
 * builder placed them at `at`; the program starts with its stack pointer
 * at `stack`.
 */
pub fn record_image(pid: u32, file: &[u8], argv: &[Vec<u8>], at: &[u64], top: u64, stack: u64) {
    let (Some(first), Some(name)) = (at.first(), argv.first()) else {
        return;
    };
    let env = at.get(argv.len()).copied().unwrap_or(top);
    let start_ms = crate::linux::call::family_ms();
    let comm = comm_of(name);
    record(pid, Exe { path: file.to_vec(), comm, args: *first, env, end: top, stack, start_ms });
}
