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

//! The POSIX classes a bracket expression may name, `[:digit:]` and the
//! rest, in the C locale, byte by byte.

/// The POSIX classes, in the C locale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Named {
    Alnum,
    Alpha,
    Blank,
    Cntrl,
    Digit,
    Graph,
    Lower,
    Print,
    Punct,
    Space,
    Upper,
    Xdigit,
}

impl Named {
    pub(super) fn admits(self, b: u8) -> bool {
        match self {
            Named::Alnum => b.is_ascii_alphanumeric(),
            Named::Alpha => b.is_ascii_alphabetic(),
            Named::Blank => matches!(b, b' ' | b'\t'),
            Named::Cntrl => b.is_ascii_control(),
            Named::Digit => b.is_ascii_digit(),
            Named::Graph => b.is_ascii_graphic(),
            Named::Lower => b.is_ascii_lowercase(),
            Named::Print => b.is_ascii_graphic() || b == b' ',
            Named::Punct => b.is_ascii_punctuation(),
            Named::Space => matches!(b, b' ' | b'\t'..=b'\r'),
            Named::Upper => b.is_ascii_uppercase(),
            Named::Xdigit => b.is_ascii_hexdigit(),
        }
    }
}

/// A `[:name:]` class at `j`, and where it ends; None for any other text,
/// which is then read as members.
pub(super) fn named(text: &[u8], j: usize) -> Option<(Named, usize)> {
    let body = text.get(j..)?.strip_prefix(b"[:")?;
    let len = body.windows(2).position(|w| w == b":]")?;
    let class = match body.get(..len)? {
        b"alnum" => Named::Alnum,
        b"alpha" => Named::Alpha,
        b"blank" => Named::Blank,
        b"cntrl" => Named::Cntrl,
        b"digit" => Named::Digit,
        b"graph" => Named::Graph,
        b"lower" => Named::Lower,
        b"print" => Named::Print,
        b"punct" => Named::Punct,
        b"space" => Named::Space,
        b"upper" => Named::Upper,
        b"xdigit" => Named::Xdigit,
        _ => return None,
    };
    Some((class, j.checked_add(4)?.checked_add(len)?))
}
