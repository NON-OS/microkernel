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

//! Any text as an address: the parser either refuses it or gives a URL that
//! reads back as itself once written out, and joining any text onto it,
//! its authority and its request target never panic.

#![no_main]

use capsule_browser_proofs::browser::url::{authority, join, parse, request_target, to_string};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let Some(url) = parse(&text) else { return };
    let written = to_string(&url);
    let again = parse(&written).expect("a written URL parses");
    assert_eq!(to_string(&again), written, "{text:?} wrote {written:?}");
    let _ = (authority(&url), request_target(&url));
    let _ = join(&url, &text);
});
