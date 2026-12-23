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
//! Cell order.
//! A cell whose `recognized` field happens to read zero at the wrong hop: its
//! digest decides, the hop it was not from keeps its state, and the field is
//! put back so the right hop can still check it.

use super::onion_fixture::{chain, message};
use crate::cell::{put_digest, unpack, PAYLOAD_BYTES};
use crate::circuit::{open, Hop};

/// A cell from hop `origin`, as it leaves `origin` and as it reaches the
/// client after every hop nearer has wrapped it.
fn from(relays: &mut [Hop], origin: usize, n: u32) -> ([u8; PAYLOAD_BYTES], [u8; PAYLOAD_BYTES]) {
    let mut payload = message(2, 7, &n.to_be_bytes());
    relays[origin].backward_digest.update(&payload[..]);
    let digest = relays[origin].backward_digest.peek();
    put_digest(&mut payload, &digest);
    relays[origin].backward.apply(&mut payload[..]);
    let left = payload;
    for index in (0..origin).rev() {
        relays[index].backward.apply(&mut payload[..]);
    }
    (left, payload)
}

#[test]
fn a_cell_recognized_at_the_guard_with_a_wrong_digest_is_not_opened() {
    let (mut relays, mut client) = (chain(), chain());
    let mut forged = message(2, 7, b"forged");
    put_digest(&mut forged, &[0xEE; 20]);
    relays[0].backward.apply(&mut forged[..]);
    assert!(open(&mut client, &mut forged).is_none());
    // The guard's digest was left as it was: its next real cell verifies.
    let (_, mut real) = from(&mut relays, 0, 1);
    assert_eq!(open(&mut client, &mut real).map(|o| o.hop), Some(0));
}

#[test]
fn a_middle_cell_that_reads_recognized_at_the_guard_still_opens_at_the_middle() {
    let (mut relays, mut client) = (chain(), chain());
    let mut seen = false;
    for n in 0..1_000_000u32 {
        let (left, mut cell) = from(&mut relays, 1, n);
        let rare = unpack(&left).recognized == 0;
        assert_eq!(open(&mut client, &mut cell).map(|o| o.hop), Some(1), "cell {n}");
        if rare {
            seen = true;
            break;
        }
    }
    assert!(seen, "a middle cell whose field reads zero at the guard came along");
}
