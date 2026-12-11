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

//! The time of one honest device proof and its check on this machine, for
//! tools/nonos-proving-bench. Ignored by default, as a measurement and not a
//! test: `cargo test --release device_proof_time -- --ignored --nocapture`,
//! with RAYON_NUM_THREADS naming the threads.

use std::time::Instant;

use super::fixture::{fixture, ENTROPY};
use crate::prove::{prove, verify};

#[test]
#[ignore = "a measurement; run it by name with --ignored"]
fn device_proof_time() {
    let f = fixture();
    let t = Instant::now();
    let p = prove(&f.st, &f.w, &ENTROPY).expect("an honest proof");
    let prove_ms = t.elapsed().as_millis();
    let t = Instant::now();
    assert_eq!(verify(&f.st, &p), Ok(()));
    let verify_ms = t.elapsed().as_millis();
    println!("[DEVICE-PROOF] prove {prove_ms} ms, verify {verify_ms} ms");
}
