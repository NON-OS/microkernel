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

//! Any bytes as what a CCID reader sends: a 16-bit little-endian length,
//! that many bytes of configuration descriptors, then transfers, each a
//! 16-bit little-endian length and that many bytes. The reader lookup
//! never panics and keeps no message size past 4 KiB (MESSAGE_MAX in
//! reader.rs); a reply's data is exactly the dwLength it names, inside the
//! transfer; a slot notice marks no slot the reader does not have; an ATR
//! of any length is judged without panic.

#![no_main]

use ccid_proofs::ccid::{atr_fits, find_reader, reply, Slots, HEADER};
use libfuzzer_sys::fuzz_target;

const MESSAGE_MAX: usize = 4096;

fn chunk(b: &[u8]) -> Option<(&[u8], &[u8])> {
    let (len, rest) = b.split_first_chunk::<2>()?;
    Some(rest.split_at((u16::from_le_bytes(*len) as usize).min(rest.len())))
}

fuzz_target!(|data: &[u8]| {
    let Some((raw, mut rest)) = chunk(data) else { return };
    let max_slot = match find_reader(raw) {
        Some(Ok(r)) => {
            assert!(r.max_message <= MESSAGE_MAX);
            r.max_slot
        }
        _ => 0,
    };
    let mut slots = Slots::default();
    while let Some((t, next)) = chunk(rest) {
        if let Some(r) = reply(t) {
            let named = u32::from_le_bytes([t[1], t[2], t[3], t[4]]) as usize;
            assert_eq!(r.data.len(), named);
            assert!(t.get(HEADER..HEADER + named).is_some());
        }
        slots.seen(t, max_slot);
        for s in u16::from(max_slot) + 1..64 {
            assert!(!slots.take_changed(s as u8), "slot {s} past the reader's marked");
        }
        let _ = atr_fits(t);
        rest = next;
    }
});
