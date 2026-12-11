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

//! The words a line may carry, each read or refused on its own.

use crate::hash::unhex;
use crate::limits::{MAX_ID, MAX_MODEL, MAX_NUMBER, MAX_PATH, MAX_PROJECT};

fn named(word: &[u8], max: usize, extra: &[u8]) -> bool {
    (1..=max).contains(&word.len())
        && word.iter().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || extra.contains(b))
}

pub fn project(word: &[u8]) -> Result<&[u8], &'static str> {
    match named(word, MAX_PROJECT, b"-") {
        true => Ok(word),
        false => Err("a project name is 1 to 64 of a-z, 0-9 and -"),
    }
}

pub fn id(word: &[u8]) -> Result<&[u8], &'static str> {
    match named(word, MAX_ID, b"-") {
        true => Ok(word),
        false => Err("a task id is 1 to 32 of a-z, 0-9 and -"),
    }
}

pub fn model(word: &[u8]) -> Result<&[u8], &'static str> {
    match named(word, MAX_MODEL, b".-") {
        true => Ok(word),
        false => Err("a model name is 1 to 64 of a-z, 0-9, . and -"),
    }
}

/// A path or folder in the worktree (the line has made sure it is printable
/// and has no space): relative, with no empty, `.`
/// or `..` part, so it names one place however it is joined to the root.
pub fn path(word: &[u8]) -> Result<&[u8], &'static str> {
    if word.is_empty() || word.len() > MAX_PATH {
        return Err("a path is 1 to 200 bytes");
    }
    if word.split(|b| *b == b'/').any(|p| p.is_empty() || p == b"." || p == b"..") {
        return Err("a path is relative, with no empty, . or .. part");
    }
    // The box word joins folders with commas: a comma would split one in two.
    if word.contains(&b',') {
        return Err("a path has no comma");
    }
    Ok(word)
}

pub fn hash(word: &[u8]) -> Result<[u8; 32], &'static str> {
    unhex(word).ok_or("a hash is 64 lower-case hex digits")
}

/// A decimal count: no sign, no leading zero, at most 2^63 - 1.
pub fn number(word: &[u8]) -> Result<u64, &'static str> {
    const WHY: &str =
        "a number is decimal, with no sign or leading zero, at most 9223372036854775807";
    if word.is_empty()
        || !word.iter().all(u8::is_ascii_digit)
        || (word.len() > 1 && word[0] == b'0')
    {
        return Err(WHY);
    }
    word.iter()
        .try_fold(0u64, |n, d| n.checked_mul(10)?.checked_add(u64::from(d - b'0')))
        .filter(|n| *n <= MAX_NUMBER)
        .ok_or(WHY)
}

/// A title: the rest of a `task` line, printable ASCII and spaces.
pub fn title(rest: &[u8]) -> Result<&[u8], &'static str> {
    match (1..=crate::limits::MAX_TITLE).contains(&rest.len()) {
        true => Ok(rest),
        false => Err("a title is 1 to 120 bytes"),
    }
}
