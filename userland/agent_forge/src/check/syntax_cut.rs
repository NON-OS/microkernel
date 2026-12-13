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
//! A file that stops in the middle of a statement: its parser points at
//! the last line it holds, a bracket never closed or the end of the file
//! met too soon. An answer that ran out of room ends this way, and the
//! raw complaint names a bracket, not the missing rest of the file.

/// What the parser of a cut-off file says it never saw the end of.
const UNFINISHED: [&str; 2] = ["was never closed", "unexpected EOF"];

/// The note for a file of `text` whose parser said `said`, when the line
/// it names is the last line of the file that holds anything.
pub fn cut(path: &str, text: &str, said: &str) -> Option<String> {
    if !UNFINISHED.iter().any(|u| said.contains(u)) {
        return None;
    }
    let at: usize = said
        .rsplit_once("\", line ")?
        .1
        .split(|c: char| !c.is_ascii_digit())
        .next()?
        .parse()
        .ok()?;
    let last = text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()).last()?.0 + 1;
    (at == last).then(|| {
        format!(
            "{path} stops at line {at} in the middle of a statement, so the file was cut off: \
             write the whole file again, every function to its end.\n"
        )
    })
}
