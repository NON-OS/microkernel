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

//! Any bytes as what a server sends: the response parser, the framing
//! checks and the chunked decoder never panic and always end, and a
//! chunked body never decodes to more bytes than it came in.

#![no_main]

use capsule_browser_proofs::browser::http::chunked;
use capsule_browser_proofs::browser::http::response::{frame_len, is_complete, parse};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = (is_complete(data), frame_len(data));
    let _ = parse(data);
    if let Some(body) = chunked::decode(data) {
        assert!(body.len() <= data.len());
    }
    if let Some((body, _)) = chunked::decode_partial(data) {
        assert!(body.len() <= data.len());
    }
    let _ = (chunked::complete(data), chunked::frame_end(data));
});
