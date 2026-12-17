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

//! Whether a line of a handler may send a status. Saying no line sends a
//! status the test wanted is only fair when none can: a helper, a
//! send_error or a status held in a name sends it as well as a written
//! send_response does, so any of them counts.

/// True when `line` names `status` as a whole number, or sends a status
/// that is not written as a number.
pub fn may_send(line: &str, status: u16) -> bool {
    let n = status.to_string();
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    let whole = line.match_indices(&n).any(|(i, _)| {
        let after = line.get(i + n.len()..).and_then(|s| s.chars().next());
        let before = line.get(..i).and_then(|s| s.chars().next_back());
        !digit(before) && !digit(after)
    });
    let named = ["send_response(", "send_error("].iter().any(|s| {
        line.split_once(s).is_some_and(|(_, a)| !a.starts_with(|c: char| c.is_ascii_digit()))
    });
    whole || named
}
