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
//! mio's tokens tell a reused slot apart; its waits round up, never down
//! to a spin; and the WATCH it sends is the layout net.sockets reads.

use std::time::Duration;

use crate::ready::{
    shorter, slot_of, token_of, told, wait_for, watch_body, Told, Wait, ERR, HUP, READ, WRITE,
};

#[test]
fn a_token_names_its_slot_and_generation_and_tells_a_reused_slot_apart() {
    for (slot, gen) in [(0usize, 1u32), (1023, 7), (5, u32::MAX)] {
        assert_eq!(slot_of(token_of(slot, gen)), (slot, gen));
    }
    assert_ne!(token_of(3, 1), token_of(3, 2));
}

#[test]
fn the_watch_body_is_the_layout_net_sockets_reads() {
    let b = watch_body(0x0102_0304, READ | WRITE, 0x1122_3344_5566_7788, 501);
    assert_eq!(&b[0..4], &0x0102_0304u32.to_le_bytes());
    assert_eq!(b[4], 3);
    assert_eq!(&b[5..8], &[0, 0, 0]);
    assert_eq!(&b[8..16], &0x1122_3344_5566_7788u64.to_le_bytes());
    assert_eq!(&b[16..20], &501u32.to_le_bytes());
}

#[test]
fn a_wait_rounds_up_to_the_millisecond_and_zero_only_looks() {
    assert_eq!(wait_for(None), Wait::Forever);
    assert_eq!(wait_for(Some(Duration::ZERO)), Wait::Look);
    assert_eq!(wait_for(Some(Duration::from_nanos(1))), Wait::Ms(1));
    assert_eq!(wait_for(Some(Duration::from_micros(1500))), Wait::Ms(2));
    assert_eq!(wait_for(Some(Duration::from_millis(7))), Wait::Ms(7));
    // Never 0, which the kernel reads as forever.
    assert_ne!(wait_for(Some(Duration::from_secs(u64::MAX))), Wait::Ms(0));
    assert_eq!(shorter(Wait::Forever, Wait::Ms(10)), Wait::Ms(10));
    assert_eq!(shorter(Wait::Ms(3), Wait::Ms(10)), Wait::Ms(3));
    assert_eq!(shorter(Wait::Look, Wait::Ms(10)), Wait::Look);
}

#[test]
fn a_hang_up_is_readable_and_an_error_reaches_both_directions() {
    assert_eq!(
        told(READ),
        Told { readable: true, writable: false, read_closed: false, error: false }
    );
    assert_eq!(
        told(WRITE),
        Told { readable: false, writable: true, read_closed: false, error: false }
    );
    assert_eq!(
        told(HUP),
        Told { readable: true, writable: false, read_closed: true, error: false }
    );
    assert_eq!(told(ERR), Told { readable: true, writable: true, read_closed: false, error: true });
}
