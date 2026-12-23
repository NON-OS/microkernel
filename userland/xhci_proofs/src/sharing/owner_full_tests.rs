// NONOS Operating System (AGPL-3.0-or-later)
//! A full owner table (NKA-2026-114): configures on slot ids nobody
//! enabled are refused, so they cannot fill it; and once 128 pipes are
//! recorded a configure is refused on an unshared slot as on a shared
//! one, so no pipe is ever set up without an owner a later claimant is
//! held to, and the claimant cannot set it up either.

use super::police_tests::{ask, HID, STRANGER};
use crate::protocol::*;
use crate::slots::Sharing;

const E_PERM: i32 = -1;
const E_BUSY: i32 = -16;

fn configure(slot: u8, ep: u8) -> [u8; 6] {
    [slot, ep, 8, 0, 10, 0]
}

#[test]
fn configures_on_slots_nobody_enabled_are_refused() {
    let mut s = Sharing::default();
    for slot in 1..=32u8 {
        for ep in (0x01..=0x0F).chain(0x81..=0x8F) {
            assert_eq!(
                ask(&mut s, STRANGER, OP_ALLOC_TRANSFER_RING, &configure(slot, ep)),
                Err(E_PERM),
                "{slot} {ep:#x}"
            );
        }
    }
}

#[test]
fn a_full_table_refuses_an_unshared_pipe_and_a_claimant_cannot_take_it() {
    let mut s = Sharing::default();
    let mut taken = 0;
    'fill: for slot in 1..=8u8 {
        s.holders.set(slot, STRANGER);
        for ep in (0x01..=0x0F).chain(0x81..=0x8F) {
            match ask(&mut s, STRANGER, OP_ALLOC_TRANSFER_RING, &configure(slot, ep)) {
                Ok(()) => taken += 1,
                Err(e) => {
                    assert_eq!((e, taken), (E_BUSY, 128));
                    break 'fill;
                }
            }
        }
    }
    assert_eq!(taken, 128, "the table holds 128 pipes");
    s.holders.set(20, HID);
    assert_eq!(
        ask(&mut s, HID, OP_ALLOC_TRANSFER_RING, &configure(20, 0x81)),
        Err(E_BUSY),
        "refused, not unrecorded"
    );
    s.claims.claim(20, 3, 0, HID).unwrap();
    s.claims.claim(20, 3, 7, STRANGER).unwrap();
    assert_eq!(ask(&mut s, STRANGER, OP_ALLOC_TRANSFER_RING, &configure(20, 0x81)), Err(E_BUSY));
}
