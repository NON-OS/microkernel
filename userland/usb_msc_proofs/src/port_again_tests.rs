// NONOS Operating System (AGPL-3.0-or-later)
//! A device still on its port that took no address is asked again, spaced
//! out, each time with a port reset, and the other ports are not held up:
//! a start that was slow binds later. A device that never takes an address
//! ends given up for good, and is asked afresh once it leaves its port.

use crate::clock::at;
use crate::fixture::ready_unit;
use crate::scan::Medium;
use crate::server::serve::Server;
use crate::serving::idle;
use crate::sticks::{plug, serial};
use crate::xhci::{device, setup, Port, PORT_FREE};

/// The tries a port is given before it is given up for good (scan/ports.rs).
const MOST_TRIES: usize = 10;

/// Step `server` for `ms` of driver time, and when each address request on
/// `port` was made.
fn run(server: &mut Server, port: u8, ms: u64) -> Vec<u64> {
    let (end, mut asks) = (at() + ms, vec![]);
    while at() < end && !matches!(server.scanner.medium, Medium::Ready(_)) {
        let before = device(|d| d.addressed.iter().filter(|&&p| p == port).count());
        idle(server);
        let after = device(|d| d.addressed.iter().filter(|&&p| p == port).count());
        asks.extend((before..after).map(|_| at()));
    }
    asks
}

fn gaps(asks: &[u64]) -> Vec<u64> {
    asks.windows(2).map(|w| w[1] - w[0]).collect()
}

#[test]
fn a_device_that_never_takes_an_address_ends_given_up() {
    plug(vec![]);
    setup(|d| d.no_address = vec![(1, u32::MAX)]);
    let mut server = Server::new();
    let asks = run(&mut server, 1, 3 * 3_600_000);
    assert_eq!(asks.len(), MOST_TRIES, "given up for good: {:?}", gaps(&asks));
    let gaps = gaps(&asks);
    assert!(gaps[2..].iter().all(|&g| g >= 5_000), "spaced out: {gaps:?}");
    assert!(asks[MOST_TRIES - 1] - asks[0] <= 10 * 60_000, "within minutes: {gaps:?}");
    let report = &server.scanner.report;
    assert_eq!((report.connected, report.closed), (1, 1), "still listed, given up");
}

#[test]
fn a_slow_start_is_asked_again_and_binds() {
    plug(ready_unit(1000));
    setup(|d| d.no_address = vec![(1, 5)]);
    let mut server = Server::new();
    let asks = run(&mut server, 1, 30 * 60_000);
    assert!(matches!(server.scanner.medium, Medium::Ready(_)), "bound: {:?}", gaps(&asks));
    assert_eq!(asks.len(), 6, "asked again until it took an address");
    let resets = device(|d| d.enabled);
    assert_eq!(resets, 6, "each try a new slot, and so a new port reset");
}

#[test]
fn a_port_that_never_answers_does_not_hold_up_another() {
    plug(ready_unit(1000));
    let ports = vec![Port { id: 1, owner: PORT_FREE }, Port { id: 2, owner: PORT_FREE }];
    setup(|d| {
        (d.ports, d.no_address) = (ports, vec![(1, u32::MAX)]);
        d.serials.push((2, serial("NONOS2")));
    });
    let (t0, mut server) = (at(), Server::new());
    let _ = run(&mut server, 1, 60_000);
    assert!(matches!(server.scanner.medium, Medium::Ready(_)), "port 2 bound");
    assert!(at() - t0 < 5_000, "before the first wait on port 1 ran out");
    assert_eq!(device(|d| *d.addressed.last().unwrap()), 2);
}

#[test]
fn a_port_given_up_is_asked_afresh_once_it_leaves() {
    plug(vec![]);
    setup(|d| d.no_address = vec![(1, u32::MAX)]);
    let mut server = Server::new();
    assert_eq!(run(&mut server, 1, 3_600_000).len(), MOST_TRIES);
    setup(|d| d.ports.clear());
    let _ = run(&mut server, 1, 10_000);
    setup(|d| {
        d.ports = vec![Port { id: 1, owner: PORT_FREE }];
        d.no_address.clear();
        d.answers = ready_unit(1000).into_iter().collect();
    });
    let asks = run(&mut server, 1, 60_000);
    assert!(matches!(server.scanner.medium, Medium::Ready(_)), "bound once plugged again");
    assert_eq!(asks.len(), 1);
}
