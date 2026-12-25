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

//! The background scan only listens. Swept over every channel of the world
//! domain, again and again, with networks on the air and one of them
//! hidden, it hands the radio no frame to send: no probe request, so no
//! address and no network name leaves the machine while nothing is joined.
//! With Wi-Fi off nothing is joined and no scan is asked for, so nothing is
//! sent at all.

use core::cell::Cell;

use nonos_wifi_core::regdom::{Band, PASSIVE_DWELL_MS, WORLD};
use nonos_wifi_core::softmac::scanner::Scanner;
use nonos_wifi_core::softmac::{Env, Radio, RxInfo};

/// A beacon from `bssid` named `ssid` (empty for a hidden one) on `channel`.
pub(super) fn beacon(bssid: [u8; 6], ssid: &[u8], channel: u8) -> Vec<u8> {
    let mut f = vec![0x80, 0x00, 0, 0];
    f.extend_from_slice(&[0xff; 6]);
    f.extend_from_slice(&bssid);
    f.extend_from_slice(&bssid);
    f.extend_from_slice(&[0, 0]);
    f.extend_from_slice(&[0; 8]);
    f.extend_from_slice(&100u16.to_le_bytes());
    f.extend_from_slice(&0x0011u16.to_le_bytes());
    f.push(0);
    f.push(ssid.len() as u8);
    f.extend_from_slice(ssid);
    f.extend_from_slice(&[3, 1, channel]);
    f
}

/// A radio that delivers, each time it is tuned, the beacons on that
/// channel, and counts every frame it is handed to send.
pub(super) struct Counting {
    pub(super) air: Vec<(Band, u8, Vec<u8>)>,
    pub(super) queue: Vec<usize>,
    pub(super) tuned: usize,
    pub(super) sent: usize,
}

impl Radio for Counting {
    fn mac(&self) -> [u8; 6] {
        [0x02, 0, 0, 0, 0xaa, 0xbb]
    }
    fn set_mac(&mut self, _mac: [u8; 6]) -> bool {
        true
    }
    fn bands(&self) -> (bool, bool) {
        (true, true)
    }
    fn tune(&mut self, band: Band, channel: u8) -> bool {
        self.tuned += 1;
        let on = |i: &usize| self.air[*i].0 == band && self.air[*i].1 == channel;
        self.queue = (0..self.air.len()).filter(on).collect();
        true
    }
    fn send(&mut self, _mpdu: &[u8]) -> bool {
        self.sent += 1;
        true
    }
    fn send_keyed(&mut self, _mpdu: &[u8]) -> bool {
        self.sent += 1;
        true
    }
    fn recv(&mut self, out: &mut [u8]) -> Option<RxInfo> {
        let f = &self.air[self.queue.pop()?].2;
        out[..f.len()].copy_from_slice(f);
        Some(RxInfo { len: f.len(), rssi_dbm: -60, decrypted: false })
    }
    fn set_bss(&mut self, _bssid: Option<[u8; 6]>) {}
}

pub(super) struct Clock(pub(super) Cell<u64>);

impl Env for Clock {
    fn now_ms(&self) -> u64 {
        self.0.get()
    }
    fn random(&mut self, out: &mut [u8]) -> bool {
        out.fill(7);
        true
    }
}

#[test]
fn the_background_scan_sends_nothing() {
    let air = vec![
        (Band::Ghz2, 1, beacon([2, 0, 0, 0, 0, 1], b"Home", 1)),
        (Band::Ghz2, 6, beacon([2, 0, 0, 0, 0, 2], b"", 6)),
        (Band::Ghz5, 36, beacon([2, 0, 0, 0, 0, 3], b"Cafe", 36)),
        (Band::Ghz5, 149, beacon([2, 0, 0, 0, 0, 4], b"Library", 149)),
    ];
    let mut radio = Counting { air, queue: Vec::new(), tuned: 0, sent: 0 };
    let clock = Clock(Cell::new(0));
    let mut scanner = Scanner::new();
    // Many sweeps of the whole domain, a dwell a step.
    for _ in 0..2_000 {
        scanner.step(&mut radio, &clock, WORLD);
        clock.0.set(clock.0.get() + u64::from(PASSIVE_DWELL_MS));
    }
    assert!(radio.tuned > 100, "it swept: tuned {} times", radio.tuned);
    assert!(scanner.results().count() >= 3, "it heard the networks");
    assert_eq!(radio.sent, 0, "a listening scan hands the radio nothing to send");
}
