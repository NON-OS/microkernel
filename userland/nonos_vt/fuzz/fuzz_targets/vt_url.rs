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

//! The link finder under any line of text: each link it returns starts with
//! a scheme, holds only link characters and never ends on punctuation.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_vt::url::find_urls;

const SCHEMES: [&str; 6] = ["https://", "http://", "file://", "ftp://", "ssh://", "git://"];

fn link_char(c: char) -> bool {
    !c.is_whitespace() && !c.is_control() && !"<>\"'`{}|\\^".contains(c)
}

fuzz_target!(|data: &[u8]| {
    let text: Vec<char> = String::from_utf8_lossy(data).chars().collect();
    let mut last = 0;
    for (start, end) in find_urls(&text) {
        assert!(last <= start && start < end && end <= text.len());
        last = end;
        let link: String = text[start..end].iter().collect();
        let lower = link.to_ascii_lowercase();
        let scheme = SCHEMES.iter().find(|s| lower.starts_with(*s)).unwrap();
        assert!(link.len() > scheme.len());
        assert!(text[start..end].iter().all(|&c| link_char(c)));
        assert!(!".,;:!?".contains(text[end - 1]));
    }
});
