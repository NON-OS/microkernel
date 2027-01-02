// NONOS Operating System (AGPL-3.0-or-later)
//! Two adapters in the machine at once, on one controller.

use super::each_adapter;
use crate::client::{came, send, socket};
use crate::desk::Desk;

/// Each pair of drivers that follow each other in the order of net.core
/// (src/services/registry/nics.rs), the one it prefers first.
const PAIRS: [[&str; 2]; 5] = [
    ["ecm", "ncm"],
    ["ncm", "rndis"],
    ["rndis", "ax88179"],
    ["ax88179", "rtl8153"],
    ["ecm", "rtl8153"],
];

/// Both in from boot, a lease through the preferred one.
fn both(pair: &[&'static str; 2]) -> Desk {
    let d = Desk::new(pair);
    d.ports.iter().for_each(|c| c.since_boot());
    assert!(d.within(30_000, |d| d.leased() == Some(pair[0])), "{pair:?}: no lease");
    d
}

#[test]
fn each_driver_takes_its_own_and_one_carries_the_lease() {
    for pair in &PAIRS {
        let d = both(pair);
        assert!(!d.within(30_000, |d| d.leased() != Some(pair[0])), "{pair:?}: the lease moved");
        assert_eq!(d.leases(0), 1, "{pair:?}: leased again");
    }
}

#[test]
fn with_the_used_one_pulled_the_other_takes_over() {
    for pair in &PAIRS {
        let d = both(pair);
        d.ports[0].unplug();
        assert!(d.within(30_000, |d| d.leased() == Some(pair[1])), "{pair:?}: no lease");
        d.ports[0].plug();
        assert!(d.within(60_000, |d| d.leased() == Some(pair[0])), "{pair:?}: not taken back");
    }
}

#[test]
fn with_the_cable_of_the_used_one_pulled_the_other_takes_over() {
    for pair in &PAIRS {
        let d = both(pair);
        d.ports[0].carrier(false);
        assert!(d.within(30_000, |d| d.leased() == Some(pair[1])), "{pair:?}: no lease");
    }
}

#[test]
fn an_unused_one_pulled_and_put_back_still_takes_over() {
    for pair in &PAIRS {
        let d = both(pair);
        d.ports[1].unplug();
        assert!(!d.within(20_000, |d| d.leased() != Some(pair[0])), "{pair:?}: the lease moved");
        d.ports[1].plug();
        d.within(5_000, |_| false);
        d.ports[0].unplug();
        assert!(d.within(60_000, |d| d.leased() == Some(pair[1])), "{pair:?}: no lease");
    }
}

each_adapter!(
    of_two_alike_the_second_carries_on_when_the_first_goes,
    the_network_behind_the_second_is_asked_for_a_lease,
    calls_given_up_on_do_not_hide_the_drop,
);

/// The bind took the driver longer than net.core waits for an answer.
fn calls_given_up_on_do_not_hide_the_drop(name: &'static str) {
    let d = both(&[name, name]);
    d.late.set(4);
    d.ports[0].unplug();
    assert!(d.within(30_000, |d| d.leases(1) == 1), "the lease of the first was kept");
    assert!(d.within(5_000, |d| d.leased().is_some()), "no lease");
}

/// The driver is on the second before net.core next asks for the link.
fn the_network_behind_the_second_is_asked_for_a_lease(name: &'static str) {
    let d = both(&[name, name]);
    d.ports[0].unplug();
    assert!(d.within(30_000, |d| d.leases(1) == 1), "the lease of the first was kept");
    assert!(d.within(5_000, |d| d.leased().is_some()), "no lease");
}

fn of_two_alike_the_second_carries_on_when_the_first_goes(name: &'static str) {
    let d = both(&[name, name]);
    assert!(!d.within(30_000, |d| d.leased().is_none()), "the lease was lost");
    assert_eq!(d.ports[1].look().seen.addressed, 0, "one driver, one adapter");
    d.ports[0].unplug();
    assert!(d.within(30_000, |d| d.ports[1].look().seen.addressed == 1), "never bound");
    let s = socket(4000);
    let echoed = |_: &Desk| {
        send(s, 7);
        came(s).is_some()
    };
    assert!(d.within(30_000, echoed), "no frame comes back through the second");
    assert!(d.ports[1].look().router.echoed > 0);
    let station = |at: usize| d.ports[at].look().router.stations.clone();
    assert_eq!(station(0), station(1), "the station address of the run");
}
