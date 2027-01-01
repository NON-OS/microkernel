// NONOS Operating System (AGPL-3.0-or-later)
//! Plugged in with a cable: a link, a lease, and full frames both ways.

use super::each_adapter;
use crate::router_dhcp::LEASED;
use crate::world::{World, FULL};

each_adapter!(a_lease_comes_over_it, full_frames_come_back_whole);

fn a_lease_comes_over_it(name: &str) {
    let w = World::up(name);
    assert!(w.within(5_000, |w| w.leased() == Some(LEASED.octets())), "no lease");
    let s = w.cable.look();
    assert_eq!((s.router.discovers, s.router.acks), (1, 1));
    assert_eq!(s.router.stations.len(), 1, "one station on the wire");
    assert_eq!(s.router.stations[0].0, w.mac, "the one net.core was told");
}

fn full_frames_come_back_whole(name: &str) {
    let w = World::up(name);
    assert!(w.within(5_000, |w| w.leased().is_some()), "no lease");
    let s = w.socket(4000);
    for fill in 1..=40 {
        assert!(w.send(s, fill));
        let mut back = None;
        for _ in 0..200 {
            w.within(10, |_| true);
            back = w.came(s);
            if back.is_some() {
                break;
            }
        }
        assert!(back.as_deref() == Some(&[fill; FULL][..]), "datagram {fill} came back changed");
    }
    assert_eq!(w.cable.look().router.echoed, 40);
}
