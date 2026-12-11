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

//! `refused`: logs a refused mapping size and reason, then answers ENOMEM.

/*
 * ENOMEM, said with the size it was for: a load that fails names why.
 */

use crate::linux::abi::errno;

pub fn refused(why: &str, span: u64) -> u64 {
    let line = alloc::format!("[LINUX] mapping of {span} bytes refused: {why}\n");
    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
    errno::fail(errno::ENOMEM)
}
