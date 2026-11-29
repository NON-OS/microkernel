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

//! The child half: report what arrived, then show that a process holding no
//! ProcessSpawn is turned away by both spawn calls at their gates.

use std::io::Read;

pub const EXIT: i32 = 7;

pub fn run() -> i32 {
    let args: Vec<String> = std::env::args().skip(2).collect();
    println!("child argv={args:?}");
    match std::env::current_dir() {
        Ok(dir) => println!("child cwd={}", dir.display()),
        Err(e) => println!("child cwd error {e}"),
    }
    for key in ["NONOS_PROOF", "INHERITED"] {
        println!("child env {key}={}", std::env::var(key).unwrap_or_else(|_| "<unset>".into()));
    }
    let mut input = String::new();
    match std::io::stdin().read_to_string(&mut input) {
        Ok(_) => println!("child stdin={}", input.trim_end().to_uppercase()),
        Err(e) => println!("child stdin error {e}"),
    }
    // A null request: past the gate it would fault (EFAULT), so EPERM can
    // only be the gate itself.
    println!("child mspn={}", super::raw::call1(super::raw::MSPN, 0));
    println!("child mcld={}", super::raw::call1(super::raw::MCLD, 0));
    EXIT
}
