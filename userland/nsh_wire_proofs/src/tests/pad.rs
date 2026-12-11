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

//! Padding (docs/nsh/nsh-v1-wire-pace.md): every body takes the smallest
//! bucket that holds it, padding is zero and checked, and a session
//! length that is not a bucket is refused before the body is read.

use nsh_wire::pad::{pad, padded_len, unpad, BUCKETS, HEAD, SMALL_BODY};
use nsh_wire::{split, wire_len, Expect, Kind, WireError, MAX_DATA, TAG_LEN};

/// `body` as a client session frame plaintext, padded.
pub(super) fn padded(kind: Kind, body: &[u8]) -> Vec<u8> {
    let mut inner = vec![0u8; padded_len(body.len()).unwrap()];
    pad(kind, body, &mut inner).unwrap();
    inner
}

#[test]
fn every_body_takes_the_smallest_bucket_that_holds_it() {
    assert_eq!(BUCKETS, [256, 2048, 16_387]);
    assert_eq!(SMALL_BODY, 253);
    for n in 0..=MAX_DATA {
        let b = padded_len(n).unwrap();
        assert!(b >= n + HEAD && BUCKETS.contains(&b), "{n}");
        assert!(BUCKETS.iter().all(|&o| o >= b || o < n + HEAD), "{n}: a smaller bucket fits");
    }
    assert_eq!(padded_len(MAX_DATA + 1), Err(WireError::Oversize));
}

#[test]
fn a_keystroke_pads_to_these_bytes() {
    let mut out = [0xAAu8; 256];
    pad(Kind::Input, b"a", &mut out).unwrap();
    assert_eq!(&out[..4], &[0x30, 1, 0, b'a']);
    assert!(out[4..].iter().all(|&b| b == 0));
    assert_eq!(unpad(&out), Ok((0x30, &b"a"[..])));
    let mut ka = [0u8; 256];
    pad(Kind::Keepalive, &[], &mut ka).unwrap();
    assert_eq!(&ka[..3], &[0x34, 0, 0]);
}

#[test]
fn unpad_refuses_every_bent_shape() {
    let mut ok = [0u8; 256];
    pad(Kind::Input, b"hi", &mut ok).unwrap();
    assert_eq!(unpad(&ok[..255]), Err(WireError::Short), "not a bucket");
    let mut long = ok;
    long[1] = 254;
    assert_eq!(unpad(&long), Err(WireError::Short), "body past the bucket");
    let mut dirty = ok;
    dirty[255] = 1;
    assert_eq!(unpad(&dirty), Err(WireError::Reserved), "padding not zero");
    let mut wrong = [0u8; 300];
    assert_eq!(pad(Kind::Input, b"hi", &mut wrong), Err(WireError::NoRoom));
}

#[test]
fn a_session_length_that_is_no_bucket_is_refused_at_its_length_field() {
    let e = Expect::ServerSession;
    for inner in [1usize, 17, 255, 257, 2047, 16_386] {
        let n = u32::try_from(inner + TAG_LEN).unwrap().to_le_bytes();
        assert_eq!(wire_len(n, e), Err(WireError::Short), "{inner}");
    }
    for b in BUCKETS {
        let n = u32::try_from(b + TAG_LEN).unwrap().to_le_bytes();
        assert_eq!(wire_len(n, e), Ok(b + TAG_LEN));
    }
    // A handshake stage is not padded: any length up to its cap is read.
    let n = u32::try_from(17 + TAG_LEN).unwrap().to_le_bytes();
    assert!(wire_len(n, Expect::UserAuth).is_ok());
    let mut ka = [0u8; 256];
    pad(Kind::Keepalive, &[], &mut ka).unwrap();
    assert_eq!(split(&ka, e), Ok((Kind::Keepalive, &[][..])));
    assert_eq!(split(&ka, Expect::ClientSession), Ok((Kind::Keepalive, &[][..])));
    // Before the session KEEPALIVE is known but not admitted.
    assert_eq!(split(&ka, Expect::AuthResult).map(|f| f.0), Err(WireError::Order));
}
