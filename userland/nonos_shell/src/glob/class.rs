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

//! A bracket expression: `[abc]`, `[a-z]`, `[!x]` or `[^x]`, and the POSIX
//! classes such as `[[:digit:]]`, in the C locale, byte by byte. A `]`
//! first in the brackets is a member, as POSIX reads it.

use alloc::vec::Vec;

use super::named::{named, Named};

/// One bracket expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Class {
    negate: bool,
    items: Vec<Item>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Item {
    Byte(u8),
    /// Every byte from the first to the second, both included.
    Span(u8, u8),
    Named(Named),
}

impl Class {
    /// Whether the class admits `b`.
    #[must_use]
    pub fn admits(&self, b: u8) -> bool {
        let hit = self.items.iter().any(|item| match *item {
            Item::Byte(x) => x == b,
            Item::Span(lo, hi) => (lo..=hi).contains(&b),
            Item::Named(class) => class.admits(b),
        });
        hit != self.negate
    }
}

/// The class whose body starts at `at`, just past its `[`, and where the
/// component goes on past its `]`; None when no `]` closes it.
pub(super) fn bracket(text: &[u8], at: usize) -> Option<(Class, usize)> {
    let mut j = at;
    let negate = matches!(text.get(j), Some(b'!' | b'^'));
    if negate {
        j = j.checked_add(1)?;
    }
    let mut items = Vec::new();
    let mut first = true;
    loop {
        let b = *text.get(j)?;
        if b == b']' && !first {
            return Some((Class { negate, items }, j.checked_add(1)?));
        }
        first = false;
        if let Some((class, end)) = named(text, j) {
            items.push(Item::Named(class));
            j = end;
            continue;
        }
        let (lo, after) = member(text, j)?;
        let dash = text.get(after) == Some(&b'-');
        let ends = matches!(text.get(after.checked_add(1)?), Some(b']') | None);
        if dash && !ends {
            let (hi, end) = member(text, after.checked_add(1)?)?;
            items.push(Item::Span(lo, hi));
            j = end;
        } else {
            items.push(Item::Byte(lo));
            j = after;
        }
    }
}

/// The byte at `j`, a backslash making the next one literal, and where the
/// next member starts.
fn member(text: &[u8], j: usize) -> Option<(u8, usize)> {
    match *text.get(j)? {
        b'\\' => Some((*text.get(j.checked_add(1)?)?, j.checked_add(2)?)),
        b => Some((b, j.checked_add(1)?)),
    }
}
