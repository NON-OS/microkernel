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

//! The one word the window may pass the core's first start: the person's
//! display name, as the kernel admits it (app_launch_rule.rs): the prefix,
//! then the name, at most WORD_MAX bytes, no NUL and no control byte.

use alloc::string::String;

use super::start::{Phase, Start};

pub const PREFIX: &str = "--user-display-name=";
pub const WORD_MAX: usize = 96;
/// The longest name, in bytes, the word has room for.
pub const NAME_MAX: usize = WORD_MAX - PREFIX.len();

/// The word for `name`, its ends trimmed; None when that is empty, too long
/// or holds a control character.
pub fn word(name: &str) -> Option<String> {
    let name = name.trim();
    let fits = !name.is_empty() && name.len() <= NAME_MAX;
    (fits && !name.chars().any(char::is_control)).then(|| [PREFIX, name].concat())
}

/// The most characters of a name the pinned core takes on its first start.
pub const CORE_CHARS: usize = 50;

/// Characters the pinned core refuses anywhere in a display name.
const REFUSED: [char; 8] = ['#', '@', ',', '"', '\'', '/', '.', '`'];

/// Whether the pinned core takes `name`, its ends trimmed, as a display name
/// on its first start, as it answered on the host for each kind of name: a
/// name it refuses ends its first start before it listens (start.rs), so
/// the window asks again with the rule (says.rs NAME_RULE) instead.
pub fn core_takes(name: &str) -> bool {
    let name = name.trim();
    let odd = |c: char| {
        REFUSED.contains(&c)
            || (c.is_whitespace() && c != ' ')
            || matches!(c, '\u{200B}'..='\u{200F}' | '\u{2060}' | '\u{FEFF}')
    };
    name.chars().count() <= CORE_CHARS
        && !name.starts_with(['_', '-'])
        && !name.contains("  ")
        && !name.chars().any(odd)
}

impl Start {
    /// The person gave `name`; false, and nothing done, when it cannot be one
    /// or the core would not take it (core_takes).
    pub fn named(&mut self, name: &str) -> bool {
        let asked = self.phase == Phase::Ask && core_takes(name);
        let Some(w) = word(name).filter(|_| asked) else { return false };
        self.phase = Phase::Launch(Some(w));
        self.starts = 0;
        true
    }
}
