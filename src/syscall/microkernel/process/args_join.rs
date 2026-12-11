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

//! The bytes MkArgs hands back for one argv: the words joined with NUL,
//! none after the last. Pure, so host tests run it as the kernel does.

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

pub(super) fn joined(argv: &[String]) -> Vec<u8> {
    let mut blob = Vec::new();
    for (i, arg) in argv.iter().enumerate() {
        if i > 0 {
            blob.push(0);
        }
        blob.extend_from_slice(arg.as_bytes());
    }
    blob
}
