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

//! The two lower halves of the inherited-stdin check. The parent feeds the
//! middle copy's stdin and reads its stdout; the middle starts the echo copy
//! with std's defaults, which inherit both, and passes on its exit status;
//! the echo copies what it reads to what it prints. Bytes reach the echo
//! only if its stdin reads through to the middle's, and reach the parent
//! only if its stdout goes through to the middle's.

use std::io::{Read, Write};

pub fn middle() -> i32 {
    match std::process::Command::new("spawn_proof").arg("stdin-echo").status() {
        Ok(status) => status.code().unwrap_or(100),
        Err(e) => {
            println!("middle: {e}");
            101
        }
    }
}

pub fn echo() -> i32 {
    let mut got = Vec::new();
    if std::io::stdin().read_to_end(&mut got).is_err() {
        return 102;
    }
    let mut out = std::io::stdout().lock();
    if out.write_all(&got).and_then(|()| out.flush()).is_err() {
        return 103;
    }
    0
}
