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
//! Bytes after a frame never move it, a refusal is for a reason the
//! other readings agree with, and its words are the page's sentence.

#![no_main]

use browser_http_proofs::browser::http::chunked;
use browser_http_proofs::browser::http::response::refusal::Refusal;
use browser_http_proofs::browser::http::response::{
    cut_short, ends_at_close, frame_len, has_headers, is_complete, parse, read, wants_close,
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
    if let Err(why) = read(raw) {
        refused(raw, why);
    }
    let _ = cut_short(raw).words();
    // A frame or a completion stays put as more bytes arrive.
    for cut in [raw.len() / 4, raw.len() / 2, raw.len() * 3 / 4] {
        let part = &raw[..cut];
        if let Some(n) = frame_len(part) {
            assert_eq!(frame_len(raw), Some(n), "the frame moved past {cut} bytes");
        }
        assert!(!is_complete(part) || is_complete(raw), "complete at {cut}, then not");
    }
    // The body alone as chunked transfer coding.
    if let Some(end) = chunked::frame_end(raw) {
        assert!(end <= raw.len());
        assert!(chunked::complete(raw));
    }
    let _ = chunked::decode(raw);
    let _ = chunked::decode_partial(raw);
});

/// A refusal agrees with the other readings of the same bytes.
fn refused(raw: &[u8], why: Refusal) {
    let words = why.words();
    assert!(words.is_ascii() && words.ends_with('.'), "{why:?}: {words}");
    match why {
        Refusal::HeadCut { got } => {
            assert_eq!(got, raw.len());
            assert!(!has_headers(raw) && !is_complete(raw));
        }
        Refusal::NotHttp | Refusal::HeadTooLarge | Refusal::BadLength => {
            assert!(has_headers(raw) && is_complete(raw), "{why:?} could still change");
            assert_eq!(frame_len(raw), None, "{why:?} framed");
        }
        Refusal::Short { got, declared } => {
            assert!(got <= raw.len() && !is_complete(raw), "{why:?} complete");
            assert!(declared.is_none_or(|n| (got as u64) < n), "{why:?} has its length");
            assert_eq!(cut_short(raw), why);
        }
        Refusal::BadChunks | Refusal::UnknownCoding | Refusal::BadCoding => {
            assert!(has_headers(raw));
        }
    }
}
