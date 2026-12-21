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

//! The wire form of an IPC message (src/capabilities/core/msg_wire.rs),
//! mounted unchanged through the core: any bytes a caller hands an
//! endpoint call are taken exactly when they fit a message and come back
//! byte for byte, and any message, its length field included, encodes
//! without reading past its words.

#![no_main]

use libfuzzer_sys::fuzz_target;

use kernel_proofs::capabilities::core_walk::core_rule::ipc::{Msg, MSG_WORDS};
use kernel_proofs::capabilities::core_walk::core_rule::msg_wire::{decode, encode, MSG_BYTES};

fuzz_target!(|data: &[u8]| {
    match decode(data) {
        Some(msg) => {
            assert!(data.len() <= MSG_BYTES);
            let (out, len) = encode(&msg);
            assert_eq!(&out[..len], data, "bytes come back as they went in");
            assert!(out[len..].iter().all(|&b| b == 0), "nothing past the length");
        }
        None => assert!(data.len() > MSG_BYTES, "a message that fits is taken"),
    }
    if let Some((&len, rest)) = data.split_first() {
        let mut words = [0u64; MSG_WORDS];
        for (w, c) in words.iter_mut().zip(rest.chunks(8)) {
            let mut b = [0u8; 8];
            b[..c.len()].copy_from_slice(c);
            *w = u64::from_le_bytes(b);
        }
        let (_, n) = encode(&Msg { words, len });
        assert!(n <= MSG_BYTES && n == (len as usize).min(MSG_BYTES));
    }
});
