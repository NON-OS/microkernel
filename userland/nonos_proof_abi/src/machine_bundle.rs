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

//! Encode and read NPSB1 device bundles. Capsule trailers are counted.
//! Isolation entries require the isolation verifier.

use alloc::vec;
use alloc::vec::Vec;

use nonos_proof_bundle::{encoded_len, parse, write, Entry, Kind};

/// A machine bundle, read in place.
#[derive(Debug, PartialEq, Eq)]
pub struct MachineBundle<'a> {
    /// Challenge carried by the bundle.
    pub nonce: [u8; 32],
    /// Device statement and proof bytes.
    pub device: &'a [u8],
    /// The capsule trailers it reports.
    pub capsules: usize,
}

/// The NPSB1 bytes of a bundle of the one device entry; None when NPSB1
/// refuses it (an empty or overlong entry).
pub fn encode_machine(nonce: &[u8; 32], device: &[u8]) -> Option<Vec<u8>> {
    let entries = [Entry { kind: Kind::Device, bytes: device }];
    let mut out = vec![0u8; encoded_len(&entries).ok()?];
    let n = write(nonce, &entries, &mut out).ok()?;
    (n == out.len()).then_some(out)
}

/// One whole NPSB1 bundle with one Device entry and no Isolation entry.
pub fn parse_machine(b: &[u8]) -> Option<MachineBundle<'_>> {
    let bundle = parse(b).ok()?;
    let mut device = None;
    let mut capsules = 0;
    for e in bundle.entries() {
        match e.kind {
            Kind::Device => device = Some(e.bytes),
            Kind::Capsule => capsules += 1,
            Kind::Isolation => return None,
        }
    }
    Some(MachineBundle { nonce: bundle.nonce, device: device?, capsules })
}
