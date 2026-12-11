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

//! The send digest: an independent BLAKE3 agrees with it, it is not the
//! quote challenge, and every byte of a sealed bundle changes it.

use hwreport_seal::{challenge, digest, write, Sealed};

const REPORT: &[u8] = b"NONOS-HWREPORT 1\nbuild c p\nposture confined\nend 3\n";

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[test]
fn the_digest_matches_an_independent_blake3() {
    // tools/nonos_linux_pack/blake3.py over "NONOS.hwreport.send.v1" | REPORT.
    assert_eq!(
        hex(&digest(REPORT)),
        "3f7f0467991e66ba9bd197c33a548bfe571f46c0eadbb0dc834b0119d9bf8a81"
    );
}

#[test]
fn the_digest_is_not_the_challenge() {
    assert_ne!(digest(REPORT), challenge(REPORT));
}

#[test]
fn every_bundle_byte_changes_the_digest() {
    let quote = [0x5au8; 19];
    let mut b = vec![0u8; 28 + REPORT.len() + quote.len()];
    let n = write(&Sealed { report: REPORT, quote: &quote }, &mut b).expect("room");
    assert_eq!(n, b.len());
    let base = digest(&b);
    for at in 0..b.len() {
        let mut c = b.clone();
        c[at] ^= 0x80;
        assert_ne!(digest(&c), base, "byte {at}");
    }
}
