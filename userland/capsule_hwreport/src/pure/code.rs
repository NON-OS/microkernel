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

//! The confirmation code the person types: six digits, as the console
//! shows it, and nothing else but the line end and the spaces around it.

/// The codes of the kernel are below a million (src/security/send_consent).
pub const DIGITS: usize = 6;
/// The longest line read for it: a code, its spaces and its line end.
pub const LINE_MAX: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Nothing was typed, or only spaces.
    Empty,
    /// Something other than six digits.
    NotSixDigits,
}

/// The code in `line`, or why it is not one.
pub fn code(line: &[u8]) -> Result<u32, Refused> {
    let start = line.iter().position(|b| !b.is_ascii_whitespace()).ok_or(Refused::Empty)?;
    let end = line.iter().rposition(|b| !b.is_ascii_whitespace()).ok_or(Refused::Empty)?;
    let word = &line[start..=end];
    if word.len() != DIGITS || !word.iter().all(u8::is_ascii_digit) {
        return Err(Refused::NotSixDigits);
    }
    Ok(word.iter().fold(0u32, |n, d| n * 10 + u32::from(d - b'0')))
}

/// True once `got` holds a whole line or as much as is read for one.
pub fn line_done(got: &[u8]) -> bool {
    got.contains(&b'\n') || got.contains(&b'\r') || got.len() >= LINE_MAX
}
