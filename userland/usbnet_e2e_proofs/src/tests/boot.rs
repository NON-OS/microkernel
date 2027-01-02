// NONOS Operating System (AGPL-3.0-or-later)
//! An adapter in its port since before the machine started.

use super::each_adapter;
use crate::cable::Cable;
use crate::device::link_up;
use crate::world::World;

each_adapter!(
    in_its_port_before_boot_it_leases,
    a_controller_that_comes_up_after_the_driver_is_found,
    a_cable_put_in_long_after_boot_is_seen,
);

/// In its port with a cable that is `up`, its driver not started yet.
fn in_port(up: bool) -> Cable {
    let cable = Cable::default();
    cable.carrier(up);
    cable.since_boot();
    cable
}

fn leases(w: &mut World) {
    w.bind();
    assert!(w.within(5_000, |w| w.leased().is_some()), "no lease");
    let s = w.cable.look();
    assert_eq!((s.seen.addressed, s.seen.enabled.len()), (1, 1), "bound at the first try");
}

fn in_its_port_before_boot_it_leases(name: &str) {
    leases(&mut World::start(name, in_port(true)));
}

fn a_controller_that_comes_up_after_the_driver_is_found(name: &str) {
    let cable = in_port(true);
    cable.look().no_host = true;
    let mut w = World::start(name, cable);
    assert!(!w.within(120_000, |w| link_up(w.port) != Some(false)));
    w.cable.look().no_host = false;
    leases(&mut w);
}

fn a_cable_put_in_long_after_boot_is_seen(name: &str) {
    let mut w = World::start(name, in_port(false));
    // A class driver takes the link as up until its device first says.
    w.within(5_000, |w| link_up(w.port).is_none());
    assert!(!w.within(120_000, |w| link_up(w.port) != Some(false)), "a link with no cable");
    w.cable.carrier(true);
    leases(&mut w);
}
