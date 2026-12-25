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

//! The scan list in a place with more networks in range than it holds:
//! the strongest are listed whatever order the channels are swept in, a
//! weaker newcomer pushes none of them out, and networks heard with no
//! signal measured take turns in the list as they always did.

use nonos_wifi_core::scan_list::{ScanResults, MAX_RESULTS};

/// Network `i` of fifty, its name, address and signal (0 to 98).
fn net(i: u8) -> ([u8; 6], [u8; 12], u8) {
    let mut name = *b"neighbour-00";
    (name[10], name[11]) = (b'0' + i / 10, b'0' + i % 10);
    ([0x02, 0, 0, 0, 1, i], name, i * 2)
}

/// The signals the panel is sent, strongest first.
fn listed(r: &ScanResults) -> Vec<u8> {
    let mut out = [0u8; 1024];
    let n = r.encode(&mut out);
    let (mut signals, mut o) = (Vec::new(), 1);
    while o < n {
        signals.push(out[o]);
        o += 3 + out[o + 2] as usize;
    }
    signals.sort_unstable_by(|a, b| b.cmp(a));
    signals
}

#[test]
fn fifty_networks_in_range_list_the_sixteen_strongest() {
    let mut r = ScanResults::new();
    // The weakest are on the channels swept first, as in any order.
    for _ in 0..3 {
        for i in 0..50 {
            let (bssid, name, signal) = net(i);
            r.heard(bssid, &name, 1, signal);
        }
        r.end_sweep();
    }
    let strongest: Vec<u8> = (34..50).rev().map(|i| net(i).2).collect();
    assert_eq!(listed(&r), strongest);
}

#[test]
fn a_weaker_newcomer_pushes_no_listed_network_out() {
    let mut r = ScanResults::new();
    for i in 0..MAX_RESULTS as u8 {
        let (bssid, name, _) = net(i);
        r.heard(bssid, &name, 1, 50 + i);
    }
    r.end_sweep();
    r.heard([0x02, 0, 0, 0, 2, 0], b"far-away", 1, 49);
    assert_eq!(listed(&r).last(), Some(&50), "the newcomer at 49 was listed");
    r.heard([0x02, 0, 0, 0, 2, 1], b"next-door", 1, 51);
    assert_eq!(listed(&r).last(), Some(&51), "the weakest, at 50, stayed");
}

#[test]
fn networks_with_no_signal_take_turns() {
    let mut r = ScanResults::new();
    for i in 0..MAX_RESULTS as u8 {
        let (bssid, name, _) = net(i);
        r.heard(bssid, &name, 1, 0);
    }
    // Heard in this sweep, every listed one keeps its place.
    r.heard([0x02, 0, 0, 0, 2, 0], b"seventeenth", 1, 0);
    assert_eq!(r.count(), MAX_RESULTS);
    let mut out = [0u8; 1024];
    let n = r.encode(&mut out);
    assert!(!out[..n].windows(11).any(|w| w == b"seventeenth"));
    // A sweep later, it takes the place of one not heard since.
    r.end_sweep();
    r.heard([0x02, 0, 0, 0, 2, 0], b"seventeenth", 1, 0);
    let n = r.encode(&mut out);
    assert!(out[..n].windows(11).any(|w| w == b"seventeenth"));
}
