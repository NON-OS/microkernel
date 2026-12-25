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
//! A device's name as the page shows it. The octets are the device's own,
//! sent in its advertisement, so nothing in them is trusted: a byte that is
//! not text is dropped, as is every control character (which could move or
//! clear what is drawn after it) and every character that reorders or hides
//! text (the bidirectional controls, and the joiners and marks that draw
//! nothing), so a name cannot pass for another or turn the row around. Runs
//! of space become one, and a name too long for the row is cut at a word
//! with "…". A name with nothing left to show is none: the row shows the
//! address.

/// The most characters of a name the row shows, the "…" among them.
pub const SHOWN_MAX: usize = 24;

/// What a cut name ends with.
pub const CUT: char = '…';

/// Room for a shown name: `SHOWN_MAX` characters of at most four octets.
pub const NAME_ROOM: usize = SHOWN_MAX * 4;

/// A name made safe to show, held on the stack.
pub struct Shown {
    octets: [u8; NAME_ROOM],
    len: usize,
}

impl Shown {
    pub fn as_str(&self) -> &str {
        core::str::from_utf8(&self.octets[..self.len]).unwrap_or("")
    }

    fn push(&mut self, c: char) {
        let mut b = [0; 4];
        let s = c.encode_utf8(&mut b);
        if self.len + s.len() <= NAME_ROOM {
            self.octets[self.len..self.len + s.len()].copy_from_slice(s.as_bytes());
            self.len += s.len();
        }
    }
}

/// Characters that reorder text or draw nothing: the Arabic letter mark,
/// the zero-width space, joiners and directional marks, the embeddings and
/// overrides, the word joiner and invisible operators, the isolates, the
/// byte order mark, and the interlinear annotation marks (Unicode 15,
/// UAX #9, 2; Cf characters that render nothing).
fn hidden(c: char) -> bool {
    matches!(
        c,
        '\u{061C}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{FFF9}'..='\u{FFFB}'
    )
}

/// The characters of `raw` worth showing, space folded, in order.
fn kept(raw: &[u8]) -> impl Iterator<Item = char> + '_ {
    raw.utf8_chunks().flat_map(|c| c.valid().chars()).filter(|&c| !c.is_control() && !hidden(c))
}

/// `raw` made safe to show, or `None` when nothing in it is.
pub fn shown(raw: &[u8]) -> Option<Shown> {
    // Space folded and trimmed, at most one past the room, so a cut is seen.
    let mut chars = [' '; SHOWN_MAX + 1];
    let mut n = 0;
    let mut gap = false;
    for c in kept(raw) {
        if c.is_whitespace() {
            gap = n > 0;
            continue;
        }
        if gap && n < chars.len() {
            (chars[n], gap) = (' ', false);
            n += 1;
        }
        if n == chars.len() {
            break;
        }
        chars[n] = c;
        n += 1;
    }
    if n == 0 {
        return None;
    }
    let mut out = Shown { octets: [0; NAME_ROOM], len: 0 };
    if n <= SHOWN_MAX {
        chars[..n].iter().for_each(|&c| out.push(c));
        return Some(out);
    }
    // Too long: up to the last space that leaves at least half the room, or
    // cut inside the word when there is none; then the mark.
    let room = SHOWN_MAX - 1;
    let space = chars[..=room].iter().rposition(|&c| c == ' ').filter(|&i| i >= room / 2);
    let end = space.unwrap_or(room);
    chars[..end].iter().for_each(|&c| out.push(c));
    out.push(CUT);
    Some(out)
}
