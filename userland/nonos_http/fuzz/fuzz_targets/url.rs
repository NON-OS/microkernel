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

//! Any text as a url a caller hands to a fetch or a clone. Reading never
//! panics; a url taken is https, of a host that is not empty and at most 253
//! bytes; and the last segment a clone names its directory after is never
//! empty, ".", "..", or a name with a slash in it.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_http::parse_url;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = core::str::from_utf8(data) else { return };
    let Some(u) = parse_url(text) else { return };
    assert!(text.starts_with("https://"));
    assert!(!u.host.is_empty() && u.host.len() <= 253);
    if let Some(name) = u.last_segment() {
        assert!(!name.is_empty() && name != "." && name != ".." && !name.contains('/'));
    }
});
