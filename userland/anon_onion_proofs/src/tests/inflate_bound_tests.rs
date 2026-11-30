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

//! A directory document is inflated under net.anon's own bound, not the
//! 4 MiB nonos_inflate holds every other caller to: a consensus past 4 MiB
//! loads, and one past `INFLATED_MAX` is refused before it is held. The
//! streams are zlib with stored blocks, built here, so the sizes are exact.

use alloc::vec;
use alloc::vec::Vec;

use crate::directory::fetch::body;
use crate::directory::fetch::response::INFLATED_MAX;

/// `data` as a zlib stream of stored blocks.
fn zlib(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x78, 0x01];
    let mut chunks = data.chunks(65_535).peekable();
    while let Some(chunk) = chunks.next() {
        out.push(u8::from(chunks.peek().is_none()));
        let len = chunk.len() as u16;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(&(!len).to_le_bytes());
        out.extend_from_slice(chunk);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in data {
        a = (a + u32::from(byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    out.extend_from_slice(&(b << 16 | a).to_be_bytes());
    out
}

/// That stream as the body of a 200 response.
fn response(data: &[u8]) -> Vec<u8> {
    let mut out = b"HTTP/1.0 200 OK\r\nContent-Encoding: deflate\r\n\r\n".to_vec();
    out.extend_from_slice(&zlib(data));
    out
}

fn document(len: usize) -> Vec<u8> {
    (0..len).map(|i| b"r relay 0123456789\n"[i % 19]).collect()
}

#[test]
fn a_document_past_the_library_bound_loads() {
    const { assert!(nonos_inflate::MAX_OUT < INFLATED_MAX) };
    let doc = document(nonos_inflate::MAX_OUT + 1);
    assert!(nonos_inflate::zlib(&zlib(&doc)).is_none(), "the library bound refuses it");
    assert_eq!(body(&response(&doc)).as_deref(), Ok(&doc[..]));
}

#[test]
fn a_document_at_the_bound_loads_and_one_past_it_is_refused() {
    let at = document(INFLATED_MAX);
    assert_eq!(body(&response(&at)).map(|b| b.len()), Ok(INFLATED_MAX));
    assert!(body(&response(&document(INFLATED_MAX + 1))).is_err());
}
