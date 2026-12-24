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

//! What a toast says to a screen reader, once, as it goes up: its level, its
//! words as the panel shows them, and how many others are up with it.

use super::super::NotifyLevel;
use super::item::TOAST_TEXT_MAX;

/// The tag of the held log line a screen reader reads a toast from.
pub const TAG: &[u8] = b"[TOAST] ";

/// The longest line `spoken` writes: the tag, the level, the words and a
/// count of others up.
pub const SPOKEN_MAX: usize = TAG.len() + 9 + TOAST_TEXT_MAX + 16;

/// The level as a person hears it.
pub fn level_word(level: NotifyLevel) -> &'static [u8] {
    match level {
        NotifyLevel::Info => b"Note",
        NotifyLevel::Warn => b"Warning",
        NotifyLevel::Error => b"Error",
    }
}

/// "[TOAST] Warning: Battery low. 2 more." into `out`, and its length: the
/// level, the words, a full stop unless they end in one already, and, when
/// `more` others are up, how many. The words are cut where a toast cuts
/// them, so the line says what the panel shows.
pub fn spoken(text: &[u8], level: NotifyLevel, more: usize, out: &mut [u8; SPOKEN_MAX]) -> usize {
    let words = &text[..text.len().min(TOAST_TEXT_MAX)];
    let mut n = 0;
    let mut put = |bytes: &[u8]| {
        let take = bytes.len().min(SPOKEN_MAX - n);
        out[n..n + take].copy_from_slice(&bytes[..take]);
        n += take;
    };
    put(TAG);
    put(level_word(level));
    put(b": ");
    put(words);
    if !matches!(words.last(), Some(b'.' | b'!' | b'?')) {
        put(b".");
    }
    if more > 0 {
        let mut digits = [0u8; 3];
        let d = count(more.min(999), &mut digits);
        put(b" ");
        put(&digits[..d]);
        put(b" more.");
    }
    n
}

fn count(mut v: usize, out: &mut [u8; 3]) -> usize {
    let mut tmp = [0u8; 3];
    let mut k = 0;
    loop {
        tmp[k] = b'0' + (v % 10) as u8;
        k += 1;
        v /= 10;
        if v == 0 || k == 3 {
            break;
        }
    }
    for i in 0..k {
        out[i] = tmp[k - 1 - i];
    }
    k
}
