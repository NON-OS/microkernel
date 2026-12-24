// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! How often net.core's DHCP client asks with no server answering: its
//! stack built as iface/build.rs builds it, the wait between DISCOVERs given
//! on every poll as iface/no_lease.rs gives it (dhcp/backoff.rs), on a link
//! that answers nothing for ten minutes.

use smoltcp::iface::{Config, Interface, SocketSet};
use smoltcp::socket::dhcpv4::Socket as DhcpSocket;
use smoltcp::time::Instant;
use smoltcp::wire::EthernetAddress;

use super::backoff::{apply, discover_secs, line, Backoff};
use super::create::create;
use super::device::Wire;
use super::quiet_tests::dhcp;

const MAC: [u8; 6] = [0x4a, 0x4f, 0xb4, 0x97, 0x46, 0xde];
const NO_LEASE: &str = include_str!("../../../capsule_net_core/src/iface/no_lease.rs");

/// When, in ms, each DHCP frame left in `minutes` unanswered, the wait
/// given as net.core gives it when `backoff`.
fn asks(minutes: i64, backoff: bool) -> Vec<i64> {
    let mut wire = Wire::default();
    let mut config = Config::new(EthernetAddress(MAC).into());
    config.random_seed = 0x5eed_5eed_5eed_5eed;
    let mut iface = Interface::new(config, &mut wire, Instant::from_secs(0));
    let mut sockets = SocketSet::new(vec![]);
    let handle = create(&mut sockets);
    let mut at = Vec::new();
    for ms in (0..minutes * 60_000).step_by(100) {
        if backoff {
            apply(sockets.get_mut::<DhcpSocket>(handle), discover_secs(ms));
        }
        let before = wire.0.len();
        iface.poll(Instant::from_millis(ms), &mut wire, &mut sockets);
        at.extend(wire.0[before..].iter().filter(|f| dhcp(f)).map(|_| ms));
    }
    at
}

#[test]
fn an_unanswered_client_waits_longer_and_longer_up_to_a_minute() {
    let before = asks(10, false);
    let after = asks(10, true);
    println!("10 min unanswered: {} DISCOVERs, {} before", after.len(), before.len());
    assert!(before.len() >= 55, "smoltcp alone asks every 10 s: {}", before.len());
    assert!(after.len() <= 20, "{} DISCOVERs in 10 min", after.len());
    let gaps: Vec<i64> = after.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(gaps.windows(2).all(|g| g[1] >= g[0] - 100), "the wait never shrinks: {gaps:?}");
    assert!(gaps.iter().all(|&g| g <= 60_100), "a minute at most: {gaps:?}");
    assert!(gaps.iter().rev().take(3).all(|&g| g >= 59_900), "a minute in the end: {gaps:?}");
}

#[test]
fn the_first_half_minute_asks_as_often_as_before() {
    let first = |a: Vec<i64>| a.into_iter().filter(|&t| t < 30_000).count();
    assert_eq!(first(asks(1, true)), first(asks(1, false)));
    assert!(first(asks(1, true)) >= 3);
}

#[test]
fn the_wait_doubles_from_ten_seconds_to_a_minute() {
    let at = [0, 29_999, 30_000, 89_999, 90_000, 209_999, 210_000, i64::MAX];
    assert_eq!(at.map(discover_secs), [10, 10, 20, 20, 40, 40, 60, 60]);
    assert_eq!(discover_secs(-5), 10, "a clock behind the bind");
}

#[test]
fn each_longer_wait_is_said_once_and_a_lease_starts_it_again_unsaid() {
    let mut b = Backoff::new();
    let said: Vec<Option<u64>> =
        [Some(0), Some(31_000), Some(32_000), Some(100_000), Some(400_000), Some(0), None]
            .map(|w| b.step(w))
            .to_vec();
    assert_eq!(said, [None, Some(20), None, Some(40), Some(60), Some(10), None]);
    assert_eq!(line(10), None);
    assert_eq!(
        line(20).as_ref().map(|l| std::str::from_utf8(l).unwrap()),
        Some("[NET-CORE] dhcp: no server answered; asking every 20 s\n")
    );
    assert!(line(60).is_some_and(|l| l.ends_with(b"every 60 s\n")));
}

#[test]
fn net_core_gives_the_wait_on_every_check() {
    assert!(NO_LEASE.contains("let secs = waited.map_or(10, backoff::discover_secs);"));
    assert!(NO_LEASE.contains("backoff::apply(sockets.get_mut::<dhcpv4::Socket>(dhcp), secs);"));
    let check = &NO_LEASE[NO_LEASE.find("pub fn check()").expect("check")..];
    assert!(!check[..check.find("backoff::apply").unwrap()].contains("return"));
}
