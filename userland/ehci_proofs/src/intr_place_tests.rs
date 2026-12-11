// NONOS Operating System (AGPL-3.0-or-later)
//! Sharing a controller interrupt table and slots (NKA-2026-109):
//! exhaustively over every 8-entry table of four (slot, endpoint) pairs,
//! an armed endpoint gets its own entry back and a slot never takes a
//! third; and through the front, a client holds at most two empty slots,
//! so another client still enables one and arms its device.

use crate::model::{call_as, high, rig, Cx, CLIENT};
use crate::server::many::intr_place::{place, Place, PER_SLOT};
use crate::server::many::Front;
use crate::wire::ops::*;
use crate::wire::E_BUSY;

const PAIRS: [(u8, u8); 4] = [(1, 1), (1, 2), (1, 3), (2, 1)];
const LEN: usize = 8;

#[test]
fn every_table_places_an_endpoint_once_and_a_slot_at_most_twice() {
    for n in 0..5usize.pow(LEN as u32) {
        let table: Vec<Option<(u8, u8)>> = (0..LEN).map(|i| (n / 5usize.pow(i as u32)) % 5).map(|d| PAIRS.get(d.wrapping_sub(1)).copied()).collect();
        for (slot, ep) in PAIRS {
            let held = table.iter().flatten().filter(|(s, _)| *s == slot).count();
            match place(LEN, |i| table[i], slot, ep) {
                Some(Place::Have(i)) => assert_eq!(table[i], Some((slot, ep))),
                Some(Place::New(i)) => {
                    assert!(table[i].is_none() && held < PER_SLOT);
                    assert!(!table.contains(&Some((slot, ep))));
                }
                None => assert!(!table.contains(&Some((slot, ep))) && (held >= PER_SLOT || !table.contains(&None))),
            }
        }
    }
}

#[test]
fn one_client_cannot_take_every_slot_from_another() {
    let mut f: Front<Cx> = Front::new();
    assert!(f.add(rig(vec![high(), high()]).0));
    assert_eq!(call_as(&mut f, CLIENT, OP_PORT_STATUS, &[]).status, 0);
    let other = CLIENT + 1;
    for _ in 0..2 {
        assert_eq!(call_as(&mut f, other, OP_ENABLE_SLOT, &[]).status, 0);
    }
    for _ in 0..16 {
        assert_eq!(call_as(&mut f, other, OP_ENABLE_SLOT, &[]).status, E_BUSY, "empty slots past two");
    }
    let s = call_as(&mut f, CLIENT, OP_ENABLE_SLOT, &[]).data[0];
    assert_eq!(call_as(&mut f, CLIENT, OP_ADDRESS_DEVICE, &[s, 1]).status, 0);
    let r = call_as(&mut f, CLIENT, OP_ALLOC_TRANSFER_RING, &[s, 0x81, 8, 0, 10, 0]);
    assert_eq!((r.status, r.data[0]), (0, 3));
}
