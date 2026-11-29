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

//! Splitting a response and inflating the body.

extern crate alloc;

use alloc::vec::Vec;

/// Why a directory response was not usable.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ResponseError {
    NoHeaders,
    /// A status other than 200.
    Status,
    Encoding,
}

/*
 * The most a directory document may inflate to. nonos_inflate's own bound,
 * 4 MiB, suits the browser and the Linux capsule, but not Tor's consensus:
 * the microdesc consensus of 27 November 2026 holds 9,603 relays and
 * inflates to 3,438,737 bytes, 82% of that bound, so a network a fifth
 * larger would fail to load and Tor would go unavailable for no fault of
 * the network's. 8 MiB is room for about 2.4 times today's network, and the
 * heap (main.rs) is sized so a document at this bound still fits while the
 * one it replaces is held. Tor's own client bounds a directory download at
 * 16 MiB before inflating (tor-0.4.9.17 dirclient.c, MAX_DIR_DL_SIZE); the
 * compressed body is bounded where it is read (manager/body_room.rs), at this
 * bound and one block of framing.
 */
pub const INFLATED_MAX: usize = 8 * 1024 * 1024;

/// The decompressed body of a `200` response.
///
pub fn body(raw: &[u8]) -> Result<Vec<u8>, ResponseError> {
    let head_end = find(raw, b"\r\n\r\n").ok_or(ResponseError::NoHeaders)?;
    let status = raw.get(..head_end).ok_or(ResponseError::NoHeaders)?;
    if !status.starts_with(b"HTTP/1.0 200") && !status.starts_with(b"HTTP/1.1 200") {
        return Err(ResponseError::Status);
    }
    let compressed = raw.get(head_end + 4..).ok_or(ResponseError::NoHeaders)?;
    if compressed.is_empty() {
        return Ok(Vec::new());
    }
    nonos_inflate::zlib_within(compressed, INFLATED_MAX).ok_or(ResponseError::Encoding)
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if haystack.len() < needle.len() {
        return None;
    }
    (0..=haystack.len() - needle.len()).find(|at| &haystack[*at..*at + needle.len()] == needle)
}
