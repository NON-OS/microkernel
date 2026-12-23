// NONOS Operating System (AGPL-3.0-or-later)

//! What may fill a hop at all: a guard and a middle must be Fast, an
//! authority is never one, and a guard given up on stays out by its identity
//! wherever it is listed next.

use super::path_pool::{flat, pool, relay};
use crate::path::guard_pick::{draw_guard, give_up};
use crate::path::{choose, short_of, Position};

#[test]
fn a_guard_must_be_fast() {
    let mut p = pool();
    for r in p.iter_mut() {
        if r.rsa_identity[0] <= 6 {
            r.flags.guard = false;
        } else {
            (r.flags.exit, r.flags.fast) = (false, false);
        }
    }
    assert_eq!(short_of(&p, &flat()), Some(&b"no relay may be the guard"[..]));
}

#[test]
fn a_slow_relay_or_an_authority_is_never_a_hop() {
    let mut p = pool();
    let mut slow = relay([10, 13, 0, 1], 13);
    slow.flags.fast = false;
    let mut authority = relay([10, 14, 0, 1], 14);
    authority.flags.authority = true;
    for r in [&mut slow, &mut authority] {
        r.weight = 1_000_000;
    }
    p.extend([slow, authority]);
    for roll in (0..4096u64).map(|i| i.wrapping_mul(0x9E37_79B9_7F4A_7C15)) {
        for at in [Position::Guard, Position::Middle, Position::Exit] {
            let got = choose(&p, &flat(), at, &[], roll).expect("a hop");
            assert!(got.rsa_identity[0] < 13, "slow or authority drawn, roll {roll:#x}");
        }
    }
}

#[test]
fn a_guard_given_up_stays_out_by_identity_at_a_new_address() {
    let mut p = pool();
    let mut given_up = Vec::new();
    give_up(&mut given_up, &p[2]);
    p[2].address = [10, 99, 0, 1];
    p[2].weight = 1_000_000;
    for roll in (0..64u64).map(|i| i.wrapping_mul(0x9E37_79B9_7F4A_7C15)) {
        let got = draw_guard(&p, &flat(), &mut given_up, roll).expect("a guard");
        assert_ne!(got.rsa_identity, [3; 20], "roll {roll:#x}");
    }
}
