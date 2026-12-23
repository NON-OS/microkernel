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

//! A pattern component read into tokens once. A backslash makes the byte
//! after it literal, and a `[` with no closing `]` is a literal `[`, as
//! POSIX reads both.

use alloc::vec::Vec;

use super::class::{bracket, Class};

/// One step of a pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Tok {
    /// This byte, and only it.
    Lit(u8),
    /// `?`: any one byte.
    One,
    /// `*`: any run of bytes, none included.
    Run,
    /// `[...]`: one byte the class admits.
    Set(Class),
}

/// The tokens of one component, which holds no `/`.
#[must_use]
pub fn tokens(component: &[u8]) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(&b) = component.get(i) {
        i = i.saturating_add(1);
        let tok = match b {
            b'\\' => match component.get(i) {
                Some(&next) => {
                    i = i.saturating_add(1);
                    Tok::Lit(next)
                }
                None => Tok::Lit(b'\\'),
            },
            b'?' => Tok::One,
            b'*' => Tok::Run,
            b'[' => match bracket(component, i) {
                Some((class, end)) => {
                    i = end;
                    Tok::Set(class)
                }
                None => Tok::Lit(b'['),
            },
            other => Tok::Lit(other),
        };
        out.push(tok);
    }
    out
}

/// Whether the component holds a token that matches more than one byte
/// string, so it is a pattern and not a name.
#[must_use]
pub fn has_meta(component: &[u8]) -> bool {
    tokens(component).iter().any(|t| !matches!(t, Tok::Lit(_)))
}

/// The name a component of literal tokens spells, its backslashes taken
/// off; None when it holds a pattern token.
#[must_use]
pub fn literal(component: &[u8]) -> Option<Vec<u8>> {
    tokens(component)
        .into_iter()
        .map(|t| match t {
            Tok::Lit(b) => Some(b),
            Tok::One | Tok::Run | Tok::Set(_) => None,
        })
        .collect()
}
