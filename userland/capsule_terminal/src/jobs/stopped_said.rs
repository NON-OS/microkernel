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

//! What the Terminal says when Ctrl+C stopped a program: `Stopped ping.`,
//! the program by the name it was run under, a path by its last part, and
//! `Stopped.` for a job run under no name.

use alloc::vec::Vec;

pub fn stopped_line(cmdline: &[u8]) -> Vec<u8> {
    let first = cmdline.split(|&b| b == b' ').find(|w| !w.is_empty()).unwrap_or(b"");
    let name = first.rsplit(|&b| b == b'/').next().unwrap_or(b"");
    match name.is_empty() {
        true => b"Stopped.".to_vec(),
        false => [&b"Stopped "[..], name, b"."].concat(),
    }
}
