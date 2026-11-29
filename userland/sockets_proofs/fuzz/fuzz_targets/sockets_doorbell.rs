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

//! Any bytes a waiter thread could find in its inbox, read as a doorbell:
//! the decode never panics, never names an entry past the bytes it has, and
//! what it accepts encodes back to exactly the bytes it read.

#![no_main]

use libfuzzer_sys::fuzz_target;
use sockets_proofs::watch::doorbell::{encode, ENTRY, HEADER};
use sockets_proofs::watch::doorbell_read::{decode_header, entry};
use sockets_proofs::watch::table::Ready;

fuzz_target!(|data: &[u8]| {
    let Ok(h) = decode_header(data) else { return };
    let len = HEADER + usize::from(h.count) * ENTRY;
    assert!(data.len() >= len, "accepted a doorbell shorter than its count");
    let mut entries = Vec::new();
    for i in 0..h.count {
        match entry(data, &h, i) {
            Some(e) => {
                assert!(e.bits != 0 && e.bits & !0x0F == 0);
                entries.push(e);
            }
            // An entry with undefined bits is refused, and only for that.
            None => {
                let at = HEADER + usize::from(i) * ENTRY;
                let bits = u32::from_le_bytes(data[at + 8..at + 12].try_into().unwrap());
                assert!(bits == 0 || bits & !0x0F != 0);
                return;
            }
        }
    }
    assert!(entry(data, &h, h.count).is_none());
    let mut again = vec![0u8; len];
    let n = encode(h.port, h.seq, h.more, &entries, &mut again).expect("re-encode");
    assert_eq!(n, len);
    assert_eq!(&again[..], &data[..len], "the decode and the encode disagree");
    let _: &[Ready] = &entries;
});
