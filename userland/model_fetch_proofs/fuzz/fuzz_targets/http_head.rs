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

//! Any bytes as the head of the answer a mirror sends the model fetcher,
//! read as it ships (`capsule_model_fetch/src/http/head.rs`): a range taken
//! starts before its total, and a head taken, written back as a status line
//! and the headers it judges the file by, reads back the same.

#![no_main]

extern crate alloc;

use libfuzzer_sys::fuzz_target;

#[path = "../../../capsule_model_fetch/src/http/head.rs"]
mod head;

fuzz_target!(|data: &[u8]| {
    let Some(h) = head::parse(data) else { return };
    if let Some((first, total)) = h.range {
        assert!(first < total, "a range from {first} of {total} taken");
    }
    let mut text = format!("HTTP/1.1 {} X", h.status);
    if let Some(n) = h.length {
        text += &format!("\r\nContent-Length: {n}");
    }
    if let Some((first, total)) = h.range {
        text += &format!("\r\nContent-Range: bytes {first}-{}/{total}", total - 1);
    }
    if let Some(at) = &h.location {
        text += &format!("\r\nLocation: {at}");
    }
    if h.coded {
        text += "\r\nTransfer-Encoding: chunked";
    }
    let again = head::parse(text.as_bytes()).expect("a head written reads back");
    assert_eq!((again.status, again.length, again.range), (h.status, h.length, h.range));
    assert_eq!((again.location, again.coded), (h.location, h.coded), "location, coding");
});
