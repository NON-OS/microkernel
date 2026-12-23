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

//! Whether a name matches a pattern component. A `*` is matched by going
//! back to the last one only, so a pattern costs at most its length times
//! the name, never a search that grows with each `*`.

use super::pattern::{tokens, Tok};

/// Whether `name` matches the pattern `component`. A name that starts
/// with `.` matches only a pattern that starts with a literal `.`, so a
/// hidden name is never matched by `*`, `?` or a bracket.
#[must_use]
pub fn matches(component: &[u8], name: &[u8]) -> bool {
    let toks = tokens(component);
    admits(&toks, name)
}

/// As `matches`, for a pattern read into tokens already.
pub(super) fn admits(toks: &[Tok], name: &[u8]) -> bool {
    if name.first() == Some(&b'.') && toks.first() != Some(&Tok::Lit(b'.')) {
        return false;
    }
    walk(toks, name)
}

fn walk(toks: &[Tok], name: &[u8]) -> bool {
    let (mut t, mut n) = (0usize, 0usize);
    // Just past the last `*`, and the byte of the name it now starts at.
    let mut back: Option<(usize, usize)> = None;
    loop {
        match (toks.get(t), name.get(n)) {
            (Some(Tok::Run), _) => {
                t = t.saturating_add(1);
                back = Some((t, n));
                continue;
            }
            (Some(tok), Some(&b)) if one(tok, b) => {
                t = t.saturating_add(1);
                n = n.saturating_add(1);
                continue;
            }
            (None, None) => return true,
            (Some(_) | None, _) => {}
        }
        match back {
            Some((bt, bn)) if bn < name.len() => {
                let next = bn.saturating_add(1);
                back = Some((bt, next));
                (t, n) = (bt, next);
            }
            Some(_) | None => return false,
        }
    }
}

/// Whether one token that is not `*` matches the byte `b`.
fn one(tok: &Tok, b: u8) -> bool {
    match tok {
        Tok::Lit(x) => *x == b,
        Tok::One => true,
        Tok::Set(class) => class.admits(b),
        Tok::Run => false,
    }
}
