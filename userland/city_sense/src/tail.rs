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
//! What is new in the serial log tail since the last look. `MkLogTail`
//! hands back the first 64 KiB of the boot and then the latest 64 KiB, so the
//! same lines come back look after look. Until the tail is full it only
//! grows, and what is new is what lies past the length of the last look. Once
//! it is full it slides, and the reader finds where it left off by the last
//! kilobyte it read. The first look takes nothing: lines from before the
//! city watched are not misdated as happening now.

use alloc::vec::Vec;

/// The boot share of what the tail hands back, and the whole of it
/// (src/sys/serial/tail.rs).
pub const HEAD: usize = 64 * 1024;
pub const KEPT: usize = 2 * HEAD;
/// How much of what was read last is kept to find the place again.
pub const MARK: usize = 1024;

#[derive(Default)]
pub struct Tail {
    /// The length of the whole lines read last, and their last bytes.
    seen: Option<(usize, Vec<u8>)>,
}

impl Tail {
    pub fn new() -> Tail {
        Tail::default()
    }

    /// The whole lines in `text` the last look did not take.
    pub fn fresh<'a>(&mut self, text: &'a [u8]) -> &'a [u8] {
        let end = text.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
        let start = match &self.seen {
            None => end,
            Some((len, _)) if text.len() < KEPT && *len <= end => *len,
            Some((_, mark)) => match find_last(&text[..end], mark) {
                Some(at) => at + mark.len(),
                // The place slid out of the tail: all of the slid part is new.
                None => HEAD.min(end),
            },
        };
        self.seen = Some((end, text[end.saturating_sub(MARK)..end].to_vec()));
        &text[start.min(end)..end]
    }
}

fn find_last(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || needle.len() > hay.len() {
        return None;
    }
    (0..=hay.len() - needle.len()).rev().find(|&i| &hay[i..i + needle.len()] == needle)
}
