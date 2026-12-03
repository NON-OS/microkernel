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
//! What mio's selector reads is exactly what net.sockets writes: every
//! doorbell the service can write, and an ARM reply, read back exactly.
//! refuse_tests.rs holds what is not read as one; wire_tests.rs the tokens,
//! the waits and the WATCH body.

use crate::ready::{parse, Bell, DOORBELL_MAX, HUP};
use crate::watch::doorbell::{encode, MAX_ENTRIES};
use crate::watch::table::Ready;

pub(crate) fn written(seq: u64, more: bool, entries: &[Ready]) -> Vec<u8> {
    let mut buf = vec![0u8; DOORBELL_MAX];
    let n = encode(4460, seq, more, entries, &mut buf).expect("fits");
    buf.truncate(n);
    buf
}

#[test]
fn every_doorbell_the_service_writes_is_read_back_exactly() {
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    for n in [0usize, 1, 2, 17, 255, MAX_ENTRIES] {
        let entries: Vec<Ready> = (0..n)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                Ready { token: x, bits: 1 + (x % 15) as u8 }
            })
            .collect();
        let bytes = written(x, n % 2 == 1, &entries);
        assert!(bytes.len() <= DOORBELL_MAX, "the selector's buffer holds the largest");
        let bell = parse(&bytes).expect("read");
        assert_eq!(bell.seq, x);
        assert_eq!(bell.entries, entries.iter().map(|r| (r.token, r.bits)).collect::<Vec<_>>());
    }
}

#[test]
fn an_arm_reply_reads_like_a_doorbell_under_seq_zero() {
    let bytes = written(0, false, &[Ready { token: 9, bits: HUP }]);
    assert_eq!(parse(&bytes), Some(Bell { seq: 0, entries: vec![(9, HUP)] }));
}
