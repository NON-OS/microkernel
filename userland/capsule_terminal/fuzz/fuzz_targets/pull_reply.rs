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

//! Any bytes as what a web server sends a terminal pull: a response head is
//! split where it ends, a framed body lies inside the reply, and a directory
//! listing gives only names that stay inside the folder they are pulled to.

#![no_main]

extern crate alloc;

use libfuzzer_sys::fuzz_target;

#[path = "pull_reply/pull.rs"]
mod pull;
#[path = "pull_reply/term.rs"]
mod term;

use pull::{framing, http, recurse};

fn head(b: &[u8]) {
    let Some(p) = http::parse_head(b) else { return };
    let end = b.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
    assert_eq!(p.body_off, end);
    if let Ok(Some(f)) = framing::frame(b) {
        assert!(p.body_off <= f.body.start && f.body.end <= b.len());
        assert_eq!(Some(f.body.len()), p.content_length);
        assert!(f.body.len() <= framing::MAX_BODY && !p.chunked);
    }
}

fn listing(html: &[u8]) {
    for e in recurse::parse_autoindex(html) {
        let core = e.name.strip_suffix(b"/").unwrap_or(&e.name);
        assert!(!core.is_empty() && core != b"." && core != b".." && core[0] != b'?');
        assert!(!core.contains(&b'/') && !core.contains(&b'\\'));
        assert_eq!(e.is_dir, e.name.last() == Some(&b'/'));
        let mut quoted = b"href=\"".to_vec();
        quoted.extend_from_slice(&e.name);
        quoted.push(b'"');
        assert!(html.windows(quoted.len()).any(|w| w == quoted));
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, b)) = data.split_first() else { return };
    if pick & 1 == 0 {
        head(b);
    } else {
        listing(b);
    }
});
