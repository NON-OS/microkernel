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

//! `body`: the payload of a 200 answer, by its Content-Length or its chunked
//! framing; nothing for any other status or for an answer with no bytes.

use alloc::vec::Vec;

use super::chunked::dechunk;
use super::number;

pub fn body(resp: &[u8]) -> Result<Vec<u8>, u16> {
    let Some(off) = header_end(resp) else {
        return Err(20);
    };
    if !ok_status(&resp[..off]) {
        return Err(20);
    }
    let payload = &resp[off..];
    // A large node list comes back chunked, and until this stripped the framing
    // the chunk-size lines landed inside the JSON, so every record straddling a
    // chunk boundary picked up "\r\n<hex>\r\n" and dropped out of the parse.
    if transfer_encoding_chunked(&resp[..off]) {
        // An answer with no bytes is refused whichever way it is framed.
        return dechunk(payload).filter(|b| !b.is_empty()).ok_or(20);
    }
    let n = content_length(&resp[..off]).unwrap_or(payload.len());
    if n == 0 || payload.len() < n {
        return Err(20);
    }
    let mut out = Vec::with_capacity(n);
    out.extend_from_slice(&payload[..n]);
    Ok(out)
}

fn transfer_encoding_chunked(headers: &[u8]) -> bool {
    for line in headers.split(|b| *b == b'\n') {
        let line = trim_cr(line);
        if prefixed(line, b"transfer-encoding:") {
            let lower: Vec<u8> = line.iter().map(|c| c.to_ascii_lowercase()).collect();
            return lower.windows(7).any(|w| w == b"chunked");
        }
    }
    false
}

pub fn content_length(headers: &[u8]) -> Option<usize> {
    for line in headers.split(|b| *b == b'\n') {
        let line = trim_cr(line);
        if prefixed(line, b"content-length:") {
            return number::decimal(number::trim_left(&line[15..]));
        }
    }
    None
}

fn header_end(resp: &[u8]) -> Option<usize> {
    resp.windows(4).position(|w| w == b"\r\n\r\n").map(|i| i + 4)
}

fn ok_status(headers: &[u8]) -> bool {
    headers.starts_with(b"HTTP/1.1 200") || headers.starts_with(b"HTTP/1.0 200")
}

fn prefixed(line: &[u8], prefix: &[u8]) -> bool {
    line.len() >= prefix.len()
        && line[..prefix.len()].iter().zip(prefix).all(|(a, b)| a.to_ascii_lowercase() == *b)
}

fn trim_cr(line: &[u8]) -> &[u8] {
    line.strip_suffix(b"\r").unwrap_or(line)
}
