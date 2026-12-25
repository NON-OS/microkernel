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

//! A notice's words made fit to show. Any app may send a notice, and its
//! bytes went into the box as they came: a control character drawn as a
//! glyph box or moving nothing, a direction override turning the rest of
//! the line about, a stray byte that is not UTF-8 ending the text where it
//! stood (render/ui_font/lines.rs reads up to the first), and a text longer
//! than the box cut wherever its byte count ran out, mid letter. Each
//! control or format character is now a space, a run of spaces one, a byte
//! that is no letter left out, and a text the box cannot hold ends at the
//! last word that fits, or the last letter when a word is all there is,
//! with an ellipsis saying it goes on.

use super::item::TOAST_TEXT_MAX;

/// The ellipsis a cut text ends with.
const MORE: &str = "\u{2026}";

/// Whether `c` moves, hides or turns text rather than showing as itself.
fn unshown(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}')
        || c == '\u{FEFF}'
}

/// The words of `text` as a toast shows them, written to `out`; their length.
pub fn clean(text: &[u8], out: &mut [u8; TOAST_TEXT_MAX]) -> usize {
    let (mut n, mut space, mut cut) = (0, false, false);
    'text: for piece in letters(text) {
        for c in piece.chars() {
            if unshown(c) || c.is_whitespace() {
                space = n > 0;
                continue;
            }
            let need = usize::from(space) + c.len_utf8();
            if n + need > TOAST_TEXT_MAX {
                cut = true;
                break 'text;
            }
            if space {
                out[n] = b' ';
                n += 1;
                space = false;
            }
            n += c.encode_utf8(&mut out[n..]).len();
        }
    }
    if cut {
        n = room_for_more(out, n);
        out[n..n + MORE.len()].copy_from_slice(MORE.as_bytes());
        n += MORE.len();
    }
    n
}

/// Where a text of `n` bytes is cut to leave room for the ellipsis: at its
/// last space when that keeps at least half the box, else at a letter.
fn room_for_more(out: &[u8; TOAST_TEXT_MAX], mut n: usize) -> usize {
    while n + MORE.len() > TOAST_TEXT_MAX || (n > 0 && out[n] & 0xC0 == 0x80) {
        n -= 1;
    }
    if let Some(at) =
        out[..n].iter().rposition(|&b| b == b' ').filter(|&at| at >= TOAST_TEXT_MAX / 2)
    {
        n = at;
    }
    while n > 0 && out[n - 1] == b' ' {
        n -= 1;
    }
    n
}

/// The runs of `text` that are UTF-8, in order, the bytes between them left out.
fn letters(text: &[u8]) -> impl Iterator<Item = &str> {
    let mut rest = text;
    core::iter::from_fn(move || loop {
        if rest.is_empty() {
            return None;
        }
        match core::str::from_utf8(rest) {
            Ok(s) => {
                rest = &[];
                return Some(s);
            }
            Err(e) => {
                let (good, bad) = rest.split_at(e.valid_up_to());
                rest = &bad[e.error_len().unwrap_or(bad.len())..];
                if let Some(s) = core::str::from_utf8(good).ok().filter(|s| !s.is_empty()) {
                    return Some(s);
                }
            }
        }
    })
}
