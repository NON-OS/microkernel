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

// The crypto calls with the heap running out at each allocation they make
// in turn (src/syscall/dispatch/crypto and src/security/crypto_capsule):
// each answers ENOMEM, gives back every byte it took and writes nothing
// to the program, and with enough heap each answers as it does with all
// of it. An allocation the heap cannot refuse would end this test in the
// OOM path.

use crate::heap::{live, refusing_from};
use crate::model::{bytes, Space, PAGE, USER_RW};
use crate::services::lifecycle::transport::answer;
use crate::syscall::dispatch::crypto::{aead, primitives};

const BASE: u64 = 0x40_0000;
const OUT: u64 = BASE + 2 * PAGE;

/// A call by name, the bytes its capsule replies with, and the call.
type Call = (&'static str, usize, fn() -> i64);

const CALLS: &[Call] = &[
    ("seal", 100 + 16, || {
        aead::handle_crypto_encrypt(0, BASE, BASE + 64, BASE + 128, 100, OUT).value
    }),
    ("seal with AAD", 40 + 16, || {
        aead::handle_crypto_encrypt_aad(1, BASE, BASE + 64, BASE + 4 * PAGE, 47, OUT).value
    }),
    ("open", 100 - 16, || {
        aead::handle_crypto_decrypt(1, BASE, BASE + 64, BASE + 128, 100, OUT).value
    }),
    ("open with AAD", 40 - 16, || {
        aead::handle_crypto_decrypt_aad(0, BASE, BASE + 64, BASE + 4 * PAGE, 47, OUT).value
    }),
    ("HMAC", 32, || primitives::handle_hmac_sha256(BASE, 32, BASE + 64, 100, OUT).value),
    ("HKDF", 64, || primitives::handle_hkdf_sha256(BASE, 100, OUT, 64).value),
    ("X25519 public", 32, || primitives::handle_x25519_public(BASE, OUT).value),
    ("X25519 shared", 32, || primitives::handle_x25519_shared(BASE, BASE + 64, OUT).value),
];

#[test]
fn each_crypto_call_the_heap_runs_out_under_is_enomem_and_holds_nothing() {
    let space = Space::fresh();
    for p in 0..4 {
        bytes(space.map(BASE + p * PAGE, PAGE, USER_RW, true), PAGE).fill(1);
    }
    // A frame with AAD: three bytes of it, then the text.
    let frame = space.map(BASE + 4 * PAGE, PAGE, USER_RW, true);
    bytes(frame, PAGE)[..4].copy_from_slice(&3u32.to_le_bytes());
    let out = bytes(space.map(OUT, PAGE, USER_RW, true), PAGE);
    for &(name, reply, call) in CALLS {
        answer(0, &vec![9u8; reply]);
        let mut made = 0;
        for allowed in 0.. {
            out.fill(0xEE);
            let start = live();
            let (got, refused) = refusing_from(allowed, call);
            if refused == 0 {
                assert_eq!(got, reply as i64, "{name} with heap enough");
                assert!(out[..reply].iter().all(|&b| b == 9), "{name} wrote its reply");
                made = allowed;
                break;
            }
            assert_eq!(got, -12, "{name} out of heap after {allowed} allocations");
            assert_eq!(live(), start, "{name} kept heap after {allowed} allocations");
            assert!(out.iter().all(|&b| b == 0xEE), "{name} wrote after {allowed} allocations");
        }
        assert!(made >= 1, "{name} takes a request at least");
    }
}
