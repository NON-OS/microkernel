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

//! Any pattern and flags against any text through the regular expression
//! engine scripts' RegExp runs on: it never panics and always ends (a hang
//! is a libFuzzer timeout, a pattern that backtracks without bound found),
//! and every match and group lies inside the text, at or after where the
//! search started.

#![no_main]

use capsule_browser_proofs::browser::js::regex::Regex;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    // Up to the first NUL is the pattern, a byte of flags, then the text.
    let at = data.iter().position(|&b| b == 0).unwrap_or(data.len());
    let pattern = String::from_utf8_lossy(&data[..at.min(64)]);
    let rest = data.get(at + 1..).unwrap_or(&[]);
    let flags = match rest.first() {
        Some(b) if b & 1 == 1 => "gi",
        Some(_) => "g",
        None => "",
    };
    let text: Vec<char> = String::from_utf8_lossy(rest.get(1..).unwrap_or(&[])).chars().take(256).collect();
    let re = Regex::compile(&pattern, flags);
    for start in [0, text.len() / 2, text.len()] {
        let Some(m) = re.find(&text, start) else { continue };
        assert!(start <= m.start && m.start <= m.end && m.end <= text.len(), "{pattern:?}");
        for (s, e) in m.groups.iter().flatten() {
            assert!(s <= e && *e <= text.len(), "{pattern:?} group {s}..{e}");
        }
    }
});
