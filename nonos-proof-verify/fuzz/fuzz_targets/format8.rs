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

//! The format 8 proof parser behind the whole check: the honest path of the
//! kernel fixture, so the path folds and every input reaches the STARK
//! verifier. An input whose first byte is even is the proof behind a format
//! 8 header; one whose first byte is odd edits a real format 8 proof (the
//! kernel slot STARKs pins, made for other words), so the proof keeps the
//! one length the decoder takes and the verifier itself is reached. No input
//! passes, and none panics: no proof was made for these words.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_attest_path::{boot_context, encode_v4, parse_v4, Kind, MAX_PROOF_V4};
use nonos_proof_verify::{blake3_of, check_v4, BOOT_EPOCH};

const ROOT: [u8; 32] = *include_bytes!("../../tests/fixture/kernel_root.bin");
const HONEST: &[u8] = include_bytes!("../../tests/fixture/kernel.trailer");
const IMAGE: &[u8] = include_bytes!("../../tests/fixture/kernel.image");
const PROOF8: &[u8] =
    include_bytes!("../../../nonos-boot-measure/src/tests/fixture/attest8_kernel.bin");

/// The real proof with `edit` laid over it from the place its first four
/// bytes name, past the header; each byte is XORed in, so a zero keeps it.
fn edited(edit: &[u8]) -> Vec<u8> {
    let mut proof = PROOF8.to_vec();
    let Some((at, bytes)) = edit.split_first_chunk::<4>() else {
        return proof;
    };
    let body = proof.len() - 5;
    let at = u32::from_le_bytes(*at) as usize % body;
    for (i, b) in bytes.iter().enumerate() {
        proof[5 + (at + i) % body] ^= b;
    }
    proof
}

fuzz_target!(|data: &[u8]| {
    let Some((&mode, rest)) = data.split_first() else {
        return;
    };
    let proof = if mode & 1 == 0 { [&b"NOX8"[..], rest].concat() } else { edited(rest) };
    let honest = parse_v4(HONEST, Kind::Kernel, MAX_PROOF_V4).expect("the fixture parses");
    let Some(t) = encode_v4(Kind::Kernel, honest.path, &proof) else {
        return;
    };
    let ctx = boot_context(&blake3_of(IMAGE), BOOT_EPOCH);
    for allow_dev in [false, true] {
        if let Err(r) = check_v4(&ROOT, Kind::Kernel, &ctx, &t, allow_dev) {
            assert_eq!(r.stage(), "stark", "refused before the verifier: {}", r.reason());
            let _ = (r.code(), r.reason());
        } else {
            panic!("a format 8 proof no one made passed");
        }
    }
});
