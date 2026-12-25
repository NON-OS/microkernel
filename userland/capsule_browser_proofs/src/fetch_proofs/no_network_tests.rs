// NONOS Operating System (AGPL-3.0-or-later)
#![cfg(test)]
//! With no link, or a link with no address, Tor refuses a page's CONNECT as
//! unavailable and its status says the network is down. The page then says
//! "No network" and what to do, at once: the browser looks up no name and
//! makes no connection of its own, and does not ask again, since nothing
//! changes until the network does. A refusal for any other reason keeps its
//! own words.

use super::fetch_fixtures::{step, url_of};
use super::fetch_wire::FakeWire;
use crate::browser::fetch::open::open;
use crate::browser::fetch::retryable_error::retryable_error;
use crate::browser::fetch::types::{Fetch, Phase};
use crate::browser::fetch::words::words;
use crate::browser::net::mixnet::status::Progress;
use crate::browser::net::mixnet::{still, Heard, Network, Way, NETWORK_DOWN, NO_NETWORK};
use nonos_route_link::Proxy;

const UNAVAILABLE: [u8; 10] = [5, 0x0A, 0, 1, 0, 0, 0, 0, 0, 0];
const TOR: Way = Way::Proxy { net: Network::Tor, port: 42, proxy: Proxy::Tor };

/// A Tor fetch of example.org taken as far as its CONNECT, then refused.
fn refused(w: &mut FakeWire) -> Fetch {
    w.mixnet = true;
    w.tor = true;
    let mut f = open(w, url_of("http://example.org/"), None).expect("open");
    step(w, &mut f);
    w.deliver(f.handle, &[5, 0]);
    step(w, &mut f);
    assert_eq!(f.phase, Phase::SocksConnect);
    w.deliver(f.handle, &UNAVAILABLE);
    w.finished.push(f.handle);
    step(w, &mut f);
    f
}

#[test]
fn no_network_is_said_at_once_with_no_lookup_or_connect() {
    let mut w = FakeWire::at(0);
    w.down = true;
    let f = refused(&mut w);
    assert_eq!(f.error, Some(NO_NETWORK));
    assert_eq!(w.down_asks, 1, "the status is asked once, after the refusal");
    assert_eq!((w.resolves, w.connects.len(), w.waited.len()), (0, 0, 0));
    assert!(!retryable_error(NO_NETWORK), "not asked again");
    assert_eq!(words(NO_NETWORK, TOR, "example.org"), NO_NETWORK);
    assert_eq!(NO_NETWORK, "No network: connect a cable or join Wi-Fi in Settings.");
}

#[test]
fn unavailable_for_another_reason_keeps_its_words() {
    let mut w = FakeWire::at(0);
    let f = refused(&mut w);
    assert_eq!(w.down_asks, 1);
    assert_ne!(f.error, Some(NO_NETWORK));
    assert!(f.error.is_some());
}

#[test]
fn the_status_line_says_it_too() {
    let p = |why| Progress { ready: false, step: 1, steps: 4, silent: None, unavailable: why };
    let down = Heard::Known(p(Some(NETWORK_DOWN)));
    assert_eq!(still(Network::Tor, Some(down)).as_deref(), Some(NO_NETWORK));
    let other = still(Network::Tor, Some(Heard::Known(p(Some(5))))).unwrap();
    assert!(other.starts_with("Tor is unavailable"), "{other}");
}
