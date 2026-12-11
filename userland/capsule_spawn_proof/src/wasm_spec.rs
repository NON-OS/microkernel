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

//! The WebAssembly core spec tests (userland/capsule_wasm_spec), when the
//! store carries them (a development image [store] wasm_spec): started after
//! the checks of this capsule and the std suite. Their lines reach serial
//! through the stdout of this process, which the child inherits; the driver writes
//! its own START and DONE lines, and this one DONE when it never started.

use std::process::Command;

pub fn run() {
    if std::fs::metadata("/capsules/wasm_spec.elf").is_err() {
        return;
    }
    match Command::new("wasm_spec").status() {
        Ok(status) => println!("NONOS wasm spec EXIT: {status}"),
        Err(e) => println!("NONOS wasm spec DONE: not started: {e}"),
    }
}
