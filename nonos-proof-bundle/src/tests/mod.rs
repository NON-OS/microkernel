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

mod frame_tests;
mod round_trip_tests;

use crate::{write, Entry, Kind};

pub(super) const NONCE: [u8; 32] = [7; 32];

pub(super) fn e(kind: Kind, bytes: &[u8]) -> Entry<'_> {
    Entry { kind, bytes }
}

/// A device statement, an isolation container and two trailers.
pub(super) fn sample() -> Vec<u8> {
    let entries = [
        e(Kind::Device, b"device-proof"),
        e(Kind::Isolation, b"NPRF-container"),
        e(Kind::Capsule, b"trailer-a"),
        e(Kind::Capsule, b"trailer-b"),
    ];
    let mut out = vec![0; 4096];
    let n = write(&NONCE, &entries, &mut out).expect("the sample writes");
    out.truncate(n);
    out
}

/// Entries framed by hand, past the writer and its order check, and sealed.
pub(super) fn framed(entries: &[Entry<'_>]) -> Vec<u8> {
    let mut b = b"NPSB1\x01\x00\x00\x00".to_vec();
    b.extend_from_slice(&NONCE);
    b.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    for x in entries {
        b.extend_from_slice(&x.kind.code().to_le_bytes());
        b.extend_from_slice(&(x.bytes.len() as u32).to_le_bytes());
        b.extend_from_slice(x.bytes);
    }
    b.extend_from_slice(&[0; 32]);
    reseal(&mut b);
    b
}

/// Recompute the closing digest after an edit, so a test reaches the check
/// it names and not the digest.
pub(super) fn reseal(b: &mut [u8]) {
    use sha2::{Digest, Sha256};
    let at = b.len() - 32;
    let d = Sha256::digest(&b[..at]);
    b[at..].copy_from_slice(&d);
}
