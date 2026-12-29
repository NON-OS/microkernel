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

//! `agent` at the terminal prompt: see words.rs for the command and lib.rs
//! for what it does. The calls of the kernel are in nonos.rs; anywhere else
//! the program only says where it runs.

#[cfg(target_os = "none")]
mod nonos;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(target_os = "none")]
    std::process::exit(nonos::run(&args));
    #[cfg(not(target_os = "none"))]
    {
        let _ = args;
        eprintln!("agent runs on NONOS, from the Terminal");
        std::process::exit(2);
    }
}
