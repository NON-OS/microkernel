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

//! Any bytes as a Brotli body (Content-Encoding: br): the decoder as the
//! response path calls it never panics, never decodes past its cap (the
//! inflate cap, and 256 times the coded size), and the same bytes framed
//! as a response decode to the same body or are refused.

#![no_main]

use browser_http_proofs::browser::http::response::parse;
use browser_http_proofs::browser::http::response::undo_coding::{br_cap, brotli};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let cap = br_cap(data.len());
    let decoded = brotli(data, cap);
    if let Some((out, done)) = &decoded {
        assert!(out.len() <= cap, "{} decoded past a cap of {cap}", out.len());
        assert!(*done, "a Brotli body is whole or refused");
    }
    let mut raw = format!("HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Encoding: br\r\nContent-Length: {}\r\n\r\n", data.len()).into_bytes();
    raw.extend_from_slice(data);
    let body = parse(&raw).map(|r| r.body);
    assert_eq!(body, decoded.map(|(out, _)| out), "framed, the same body or none");
});
