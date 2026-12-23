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

//! A line with each unquoted pattern word replaced by the paths it
//! matches. The line is read as `parse` reads it, so a quoted word, an
//! operator and the word a redirect writes to are copied as typed; each
//! match goes in as one word, quoted when it holds a byte that would end
//! a word, and parse then reads the line as if the names had been typed.

use alloc::vec::Vec;

use super::budget::{Budget, BOTH_QUOTES};
use super::path::{expand_word, Listed};
use crate::parse::{ends_word, operator, quoted};
use crate::util::is_space;

/// `line` with its patterns expanded; `list` lists a directory as the
/// word names it.
///
/// # Errors
/// The line the person is shown, when a bound is passed or a name cannot
/// be carried as one word; nothing of the line then runs.
pub fn glob_line(
    line: &[u8],
    list: &mut dyn FnMut(&[u8]) -> Listed,
) -> Result<Vec<u8>, &'static [u8]> {
    let mut out = Vec::with_capacity(line.len());
    let mut budget = Budget::default();
    let mut target = false;
    let mut i = 0;
    while let Some(&b) = line.get(i) {
        if is_space(b) {
            out.push(b);
            i = i.saturating_add(1);
            continue;
        }
        let end = if let Some((_, _, next)) = quoted(line, i) {
            target = false;
            next
        } else if let Some((op, next)) = operator(line, i) {
            // A redirect names one file, so its word is never expanded.
            target = !op.contains(&b'&') && op.iter().any(|&c| c == b'<' || c == b'>');
            out.extend_from_slice(line.get(i..next).unwrap_or_default());
            i = next;
            continue;
        } else {
            let len = line.get(i..).unwrap_or_default().iter().position(|&c| ends_word(c));
            let next = len.map_or(line.len(), |n| i.saturating_add(n));
            let word = line.get(i..next).unwrap_or_default();
            let names = if target { Vec::new() } else { expand_word(word, list, &mut budget)? };
            target = false;
            if !names.is_empty() {
                budget.put(names.len())?;
                put_names(&mut out, &names)?;
                i = next;
                continue;
            }
            next
        };
        out.extend_from_slice(line.get(i..end).unwrap_or_default());
        i = end;
    }
    Ok(out)
}

/// The names, a space between, each one word as parse reads it.
fn put_names(out: &mut Vec<u8>, names: &[Vec<u8>]) -> Result<(), &'static [u8]> {
    for (k, name) in names.iter().enumerate() {
        if k > 0 {
            out.push(b' ');
        }
        if !name.is_empty() && !name.iter().any(|&c| ends_word(c)) {
            out.extend_from_slice(name);
            continue;
        }
        let quote = match (name.contains(&b'\''), name.contains(&b'"')) {
            (false, _) => b'\'',
            (true, false) => b'"',
            (true, true) => return Err(BOTH_QUOTES),
        };
        out.push(quote);
        out.extend_from_slice(name);
        out.push(quote);
    }
    Ok(())
}
