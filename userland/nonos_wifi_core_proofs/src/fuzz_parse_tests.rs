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

//! The beacon and scan-list parsers fed octets cut short, grown past their
//! end, with lengths at their extremes and with fields repeated, from the
//! corpus in `corpus/`. Each refuses what it cannot read: no panic, nothing
//! handed back from past the end of the frame, no SSID over 32 octets, and
//! a scan reply that never outgrows its buffer or its count.

use crate::fuzz_mut::{each, inputs, unhex};
use nonos_wifi_core::dot11::ies::{beacon_tags, find_element, EID_RSN};
use nonos_wifi_core::dot11::parse::parse_beacon;
use nonos_wifi_core::rsn::parse_rsne;
use nonos_wifi_core::scan_list::{beacon_flags, ScanResults, MAX_RESULTS};

const BEACONS: [&str; 5] = [
    include_str!("../corpus/beacon/open.hex"),
    include_str!("../corpus/beacon/wpa2.hex"),
    include_str!("../corpus/beacon/wpa3_transition.hex"),
    include_str!("../corpus/beacon/probe_response.hex"),
    include_str!("../corpus/beacon/vendor_ies.hex"),
];

const RSNES: [&str; 2] =
    [include_str!("../corpus/rsne/rsne.hex"), include_str!("../corpus/rsne/rsne_long.hex")];

/// Variants made of each seed.
const PER_SEED: usize = 4_000;

/// One frame through what the scanner does with it (softmac/scanner/
/// sweep.rs): the beacon read, its flags, and the network heard.
fn scanned(f: &[u8], r: &mut ScanResults) {
    if let Some(b) = parse_beacon(f) {
        assert!(b.ssid.len() <= 32 && within(f, b.ssid));
        let flags = beacon_flags(f, b.capability);
        assert!(flags <= 0x07, "flags {flags:#x}");
        r.heard(b.bssid, b.ssid, flags, 50);
    }
    if let Some(t) = beacon_tags(f) {
        assert!(within(f, t));
        if let Some(e) = find_element(t, EID_RSN) {
            assert!(within(t, e) && e.len() >= 2);
            let _ = parse_rsne(&e[2..]);
        }
    }
}

/// The reply the panel is sent: within its buffer, its count the networks
/// it holds, each whole.
fn reply_holds(r: &ScanResults) {
    for room in [0usize, 1, 7, 64, 1024] {
        let mut out = vec![0u8; room];
        let n = r.encode(&mut out);
        assert!(n <= room.max(0));
        if room == 0 {
            continue;
        }
        let count = usize::from(out[0]);
        assert!(count <= MAX_RESULTS);
        let (mut o, mut seen) = (1, 0);
        while o < n {
            assert!(o + 3 <= n, "an entry cut short");
            let len = usize::from(out[o + 2]);
            assert!(len <= 32 && o + 3 + len <= n);
            (o, seen) = (o + 3 + len, seen + 1);
        }
        assert_eq!(seen, count);
    }
}

#[test]
fn beacons_cut_grown_and_repeated_are_read_or_refused() {
    let all = inputs(&BEACONS, 0x5eed_0b1e, PER_SEED);
    assert!(all.len() > BEACONS.len() * PER_SEED);
    each(&all, |f| scanned(f, &mut ScanResults::new()));
}

#[test]
fn rsn_elements_cut_grown_and_repeated_are_read_or_refused() {
    each(&inputs(&RSNES, 0x5eed_0a5e, PER_SEED), |body| {
        let _ = parse_rsne(body);
    });
}

#[test]
fn one_list_fed_every_variant_keeps_its_reply_whole() {
    let all = inputs(&BEACONS, 0x5eed_115e, PER_SEED / 4);
    let (mut r, mut peak) = (ScanResults::new(), 0);
    for (i, f) in all.iter().enumerate() {
        // A distinct address per frame, as fifty networks in range would
        // be, so the list fills and is taken over.
        let mut f = f.clone();
        if f.len() >= 22 {
            f[16..22].copy_from_slice(&[2, 0, 0, (i >> 16) as u8, (i >> 8) as u8, i as u8]);
        }
        scanned(&f, &mut r);
        if i % 97 == 0 {
            reply_holds(&r);
            r.end_sweep();
        }
        peak = peak.max(r.count());
    }
    assert_eq!(peak, MAX_RESULTS, "the list filled");
    reply_holds(&r);
}

#[test]
fn an_element_repeated_to_the_frame_end_is_read_once() {
    let mut f = unhex(BEACONS[1]);
    let rsn = find_element(beacon_tags(&f).unwrap(), EID_RSN).unwrap().to_vec();
    let ssid = [0x00, 0x04, b'A', b'B', b'C', b'D'];
    for _ in 0..200 {
        f.extend_from_slice(&ssid);
        f.extend_from_slice(&rsn);
    }
    let b = parse_beacon(&f).expect("still a beacon");
    assert_eq!(b.ssid, b"Riverside Libr", "the first SSID element");
    assert_eq!(beacon_flags(&f, b.capability), 0x03, "secured, WPA2");
}

/// Whether `inner` lies within `outer`: a parser handed back no octets
/// from past the end of what it was given.
pub fn within(outer: &[u8], inner: &[u8]) -> bool {
    let (o, i) = (outer.as_ptr() as usize, inner.as_ptr() as usize);
    inner.is_empty() || (i >= o && i + inner.len() <= o + outer.len())
}
