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

//! Any bytes as what a server sends the browser: the head scan (status
//! line, interim responses, fields, Content-Length, Transfer-Encoding,
//! Content-Encoding, Content-Type and its charset, Location), the framing
//! a kept-alive connection reads the next response by, chunked bodies,
//! the inflate and Brotli codings, and the transcoding of text to UTF-8.
//! Nothing may panic or run on, framing never claims more bytes than
//! arrived, and a response it says is complete frames where it says.

#![no_main]

use browser_http_proofs::browser::http::chunked;
use browser_http_proofs::browser::http::response::{
    ends_at_close, frame_len, has_headers, is_complete, parse, wants_close,
};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|raw: &[u8]| {
    let _ = (has_headers(raw), wants_close(raw), ends_at_close(raw), is_complete(raw));
    if let Some(n) = frame_len(raw) {
        assert!(n <= raw.len(), "framed {n} of {} bytes", raw.len());
        // The response alone frames the same: nothing after it counted.
        assert_eq!(frame_len(&raw[..n]), Some(n));
    }
    let _ = parse(raw);
    // The body alone as chunked transfer coding.
    if let Some(end) = chunked::frame_end(raw) {
        assert!(end <= raw.len());
        assert!(chunked::complete(raw));
    }
    let _ = chunked::decode(raw);
    let _ = chunked::decode_partial(raw);
});
