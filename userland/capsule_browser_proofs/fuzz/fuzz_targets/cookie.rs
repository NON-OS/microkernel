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

//! Any bytes as a response Set-Cookie lines, each read against a page
//! and a secure page, as a server and as those of a script. A cookie the reader
//! takes can never add a request header (no CR, LF or NUL in its name or
//! value), and its domain is lowercase, without a leading dot, and the
//! the host of the page when it is host-only.

#![no_main]

use capsule_browser_proofs::browser::cookie::absorb::set_cookie_lines;
use capsule_browser_proofs::browser::cookie::parse::{parse, Origin};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let mut lines = set_cookie_lines(data);
    lines.push(String::from_utf8_lossy(data).into_owned());
    for line in &lines {
        for (host, secure) in [("www.example.com", false), ("a.b.example.co.uk", true)] {
            let at = Origin { host, path: "/dir/page", secure };
            for script in [false, true] {
                let Some(c) = parse(line, &at, 1_700_000_000, script) else { continue };
                for s in [&c.name, &c.value] {
                    assert!(!s.contains(['\r', '\n', '\0']), "{line:?} gave {s:?}");
                }
                assert_eq!(c.domain, c.domain.to_ascii_lowercase());
                assert!(!c.domain.starts_with('.'));
                assert!(!c.host_only || c.domain == host, "{line:?}: host-only {} on {host}", c.domain);
            }
        }
    }
});
