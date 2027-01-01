// NONOS Operating System (AGPL-3.0-or-later)
//! The cable pulled out of an adapter that stays in its port.

use super::each_adapter;
use crate::world::World;

each_adapter!(a_pulled_cable_drops_the_lease_and_its_return_asks_again);

fn a_pulled_cable_drops_the_lease_and_its_return_asks_again(name: &str) {
    let w = World::up(name);
    assert!(w.within(5_000, |w| w.leased().is_some()), "no lease");
    w.cable.carrier(false);
    assert!(w.within(10_000, |w| w.leased().is_none()), "a lease with no cable");
    assert!(!w.within(5_000, |w| w.leased().is_some()));
    w.cable.carrier(true);
    assert!(w.within(20_000, |w| w.leased().is_some()), "no lease after the cable came back");
    let s = w.cable.look();
    assert!(s.router.acks >= 2, "the lease was asked for again");
    assert_eq!((s.seen.addressed, s.seen.disabled.len()), (1, 0), "the adapter was kept");
}
