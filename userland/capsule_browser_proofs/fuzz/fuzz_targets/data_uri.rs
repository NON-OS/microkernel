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
//! Any string as a data: URI an image or font source names, through the
//! decoder the capsule ships (image/data_uri.rs, mounted here): no panic; a
//! plain payload never decodes to more bytes than it holds, nor a base64
//! one to more than three for every four; and any bytes, written as a
//! percent-encoded or a base64 data: URI, decode back to themselves.

#![no_main]

extern crate alloc;

#[path = "../../../capsule_browser/src/browser/image/data_uri.rs"]
mod data_uri;

use data_uri::data_uri_bytes;
use libfuzzer_sys::fuzz_target;

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(bytes: &[u8]) -> String {
    let mut out = String::new();
    for c in bytes.chunks(3) {
        let n = (u32::from(c[0]) << 16)
            | (u32::from(*c.get(1).unwrap_or(&0)) << 8)
            | u32::from(*c.get(2).unwrap_or(&0));
        for k in 0..4 {
            if k <= c.len() {
                out.push(B64[(n >> (18 - 6 * k) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn percent(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("%{b:02X}")).collect()
}

fuzz_target!(|data: &[u8]| {
    if let Ok(uri) = core::str::from_utf8(data) {
        if let (Some(out), Some(comma)) = (data_uri_bytes(uri), uri.find(',')) {
            let payload = uri.len() - comma - 1;
            if uri[..comma].to_ascii_lowercase().contains(";base64") {
                assert!(out.len() <= payload / 4 * 3 + 3, "{} bytes from {payload}", out.len());
            } else {
                assert!(out.len() <= payload, "{} bytes from {payload}", out.len());
            }
        }
    }
    let plain = format!("data:image/png,{}", percent(data));
    assert_eq!(data_uri_bytes(&plain).as_deref(), Some(data), "percent-encoded");
    let packed = format!("data:font/woff2;base64,{}", base64(data));
    assert_eq!(data_uri_bytes(&packed).as_deref(), Some(data), "base64");
});
