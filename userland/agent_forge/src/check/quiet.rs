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

//! The output of a failed test without the frames of the runtime that
//! ran it. A JavaScript failure ends in a stack whose frames inside the
//! runtime say nothing of the code under test; they cost a small model
//! tokens on every retry and push the assertion out of what is kept.

/// The output with each stack frame inside the runtime of Node taken out.
pub fn quiet(output: &str) -> String {
    let inside = |l: &str| {
        let frame = l.trim_start_matches(['#', ' ']);
        frame.starts_with("at ") && frame.contains("node:internal/")
    };
    output.lines().filter(|l| !inside(l)).map(|l| format!("{l}\n")).collect()
}
