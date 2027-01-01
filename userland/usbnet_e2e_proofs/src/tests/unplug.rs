// NONOS Operating System (AGPL-3.0-or-later)
//! The adapter torn out of its port while frames go out through it.

use nonos_usbnet::run::LOST_AFTER;

use super::each_adapter;
use crate::device::{link_up, mac};
use crate::world::World;

each_adapter!(
    torn_out_while_sending_it_is_given_back,
    put_in_again_it_leases_with_the_same_station,
    put_in_again_at_once_it_is_found_all_the_same,
);

/// Leased and sending, then torn out in the middle of the third frame.
fn torn(name: &str) -> World {
    let w = World::up(name);
    assert!(w.within(5_000, |w| w.leased().is_some()), "no lease");
    let s = w.socket(4000);
    w.cable.look().torn_at = Some(3);
    for fill in 0..20 {
        w.send(s, fill);
        w.within(10, |_| true);
    }
    assert!(!w.cable.look().plugged, "it was sending");
    w
}

fn torn_out_while_sending_it_is_given_back(name: &str) {
    let w = torn(name);
    assert!(w.within(5_000, |w| !w.cable.look().seen.disabled.is_empty()), "never given back");
    assert!(w.within(2_000, |w| w.leased().is_none()), "a lease with no adapter");
    let gone = {
        let s = w.cable.look();
        assert_eq!(s.seen.disabled, s.seen.enabled, "its one slot, once");
        s.seen.on_gone
    };
    // A stalled look and the pipe brought back after it make a few calls each.
    assert!(gone <= 4 * LOST_AFTER, "{gone} transfers to an adapter that is gone");
    w.within(30_000, |w| link_up(w.port) == Some(true));
    let s = w.cable.look();
    assert_eq!((s.seen.on_gone, s.seen.enabled.len()), (gone, 1), "and it is left alone");
}

fn leases_again(w: &World) {
    assert!(w.within(30_000, |w| w.leased().is_some()), "no lease after it was put back");
    assert_eq!(mac(w.port), Some(w.mac), "the adapter takes frames for another station");
    let s = w.cable.look();
    assert_eq!(s.router.stations.len(), 1, "another station on the wire");
    assert_eq!(s.router.stations[0].0, w.mac);
    assert_eq!((s.seen.addressed, s.seen.enabled.len(), s.seen.disabled.len()), (2, 2, 1));
}

fn put_in_again_it_leases_with_the_same_station(name: &str) {
    let w = torn(name);
    assert!(w.within(10_000, |w| w.leased().is_none()));
    w.cable.plug();
    leases_again(&w);
}

fn put_in_again_at_once_it_is_found_all_the_same(name: &str) {
    let w = torn(name);
    w.cable.plug();
    assert!(w.within(10_000, |w| w.cable.look().seen.addressed == 2), "never addressed again");
    leases_again(&w);
}
