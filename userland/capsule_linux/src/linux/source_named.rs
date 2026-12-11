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

//! A program named by path in the arguments of the capsule.

use alloc::vec::Vec;

use nonos_libc::slice::bytes::args_into;

use crate::linux::file::{key, store_read, visible};

const MAX_ARGS: usize = 256;

/// The program the first argument names, and its bytes, or None.
pub fn named(max_image: u32) -> Option<(Vec<u8>, Vec<u8>)> {
    let mut buf = [0u8; MAX_ARGS];
    let n = args_into(&mut buf[..]);
    if n <= 0 {
        return None;
    }
    /*
     * The first argument is the path.
     */
    let args = buf.get(..n as usize)?;
    let end = args.iter().position(|b| *b == 0 || *b == b' ').unwrap_or(args.len());
    let path = args.get(..end)?;
    if path.is_empty() {
        return None;
    }
    /*
     * The argument is not that of a guest, but the program it names is a
     * Linux one and lives where Linux programs live.
     */
    let at = visible(b"/", path);
    let bytes = store_read(&key(&at), max_image).ok()?;
    Some((at, bytes))
}
