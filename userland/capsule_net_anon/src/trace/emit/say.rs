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

//! The plain trace shapes: a stage, and a stage with one or two numbers.

use nonos_libc::slice::bytes::debug_line;

use super::super::write::Line;

/// Report a step that reached a state worth naming.
pub fn say(stage: &[u8]) {
    let mut line = Line::new(stage);
    let (bytes, len) = line.finish();
    debug_line(&bytes[..len]);
}

/// Report a step with the one number that explains it.
pub fn say_num(stage: &[u8], value: u64) {
    let mut line = Line::new(stage);
    line.num(value);
    let (bytes, len) = line.finish();
    debug_line(&bytes[..len]);
}

/// Report a step with two numbers, for a count against a total or a length
/// against a limit.
pub fn say_two(stage: &[u8], first: u64, second: u64) {
    let mut line = Line::new(stage);
    line.num(first);
    line.num(second);
    let (bytes, len) = line.finish();
    debug_line(&bytes[..len]);
}
