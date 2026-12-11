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

//! Any bytes: the parser never panics, and a bundle it accepts is canonical.
//! Writing its entries again with its nonce gives the same bytes, so no
//! second encoding of one bundle parses. Half the inputs start from a valid
//! bundle with a fresh digest, so the search reaches past the digest check.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_proof_bundle::{parse, write, Entry};
use sha2::{Digest, Sha256};

fn check(b: &[u8]) {
    let Ok(p) = parse(b) else { return };
    let entries: Vec<Entry<'_>> = p.entries().collect();
    assert_eq!(entries.len(), p.len());
    let mut out = vec![0; b.len()];
    let n = write(&p.nonce, &entries, &mut out).expect("an accepted bundle writes");
    assert_eq!(&out[..n], b, "an accepted bundle is not canonical");
}

fuzz_target!(|data: &[u8]| {
    check(data);
    if data.len() > 32 {
        let mut b = data.to_vec();
        let at = b.len() - 32;
        let d = Sha256::digest(&b[..at]);
        b[at..].copy_from_slice(&d);
        check(&b);
    }
});
