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

//! The proposal the key holder reads from a Terminal: any bytes are taken
//! or refused, never a panic; the summary shown to the person and the seal
//! take exactly the same proposals; and one that is taken, sealed under the
//! key, is read by another machine (nonos_dev_release_check::listed) as a
//! listing of that very app under that key. So nothing is signed that the
//! importing side would read as anything else.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_dev_listing::{seal, summary};
use nonos_dev_release_check::listed;
use nonos_ed25519::{sign, KeyPair};

fuzz_target!(|data: &[u8]| {
    let kp = KeyPair::from_seed([9; 32]);
    let shown = summary(data, kp.public);
    let sealed = seal(data, kp.public, 1, 2, |b| sign(&kp, b).to_bytes());
    match (shown, sealed) {
        (Ok((name, _, _)), Ok(index)) => {
            let l = listed(&index, &name).expect("a sealed proposal reads as its own app");
            assert_eq!(l.publisher, kp.public);
        }
        (Err(a), Err(b)) => assert_eq!(a, b),
        (a, b) => panic!("the summary and the seal disagree: {a:?} {:?}", b.map(|v| v.len())),
    }
});
