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
//! The work as the agent loop reports it (abi/event_log_agents.md): the
//! Text that fits its room: cut at the end with dots, or wrapped onto lines.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use nonos_app_skeleton::PaintBuffer;

/// The longest start of `text` that fits `room` pixels, with "..." when cut:
/// cut at a space, so no word is cut in two; a first word that alone has no
/// room is cut a character at a time.
pub fn fit(fb: &PaintBuffer, text: &str, room: i32, size: f32) -> String {
    if fb.measure_ttf(text, size) <= room {
        return String::from(text);
    }
    for (at, _) in text.match_indices(' ').collect::<Vec<_>>().into_iter().rev() {
        let cut = format!("{}...", text[..at].trim_end());
        if !text[..at].trim().is_empty() && fb.measure_ttf(&cut, size) <= room {
            return cut;
        }
    }
    let mut end = text.len();
    while end > 0 {
        end -= 1;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let cut = format!("{}...", text[..end].trim_end());
        if fb.measure_ttf(&cut, size) <= room {
            return cut;
        }
    }
    String::new()
}

/// `text` broken on spaces into lines no wider than `room`, at most `max`.
pub fn wrap(fb: &PaintBuffer, text: &str, room: i32, size: f32, max: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        let next = if line.is_empty() { String::from(word) } else { format!("{line} {word}") };
        if fb.measure_ttf(&next, size) > room && !line.is_empty() {
            lines.push(core::mem::replace(&mut line, String::from(word)));
        } else {
            line = next;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    if lines.len() > max {
        lines.truncate(max);
        if let Some(last) = lines.last_mut() {
            *last = fit(fb, &format!("{last} ..."), room, size);
        }
    }
    lines
}

/// "21.2 s" for 21193 ms.
pub fn secs(ms: u64) -> String {
    format!("{}.{} s", ms / 1000, (ms % 1000) / 100)
}
