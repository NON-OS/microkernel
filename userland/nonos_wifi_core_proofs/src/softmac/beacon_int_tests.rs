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

//! The beacon interval a station keeps (NKA-2026-112): for every interval
//! a beacon can advertise, the one kept is 1 to 1000 time units, the
//! advertised one when it is in that range; and the RTL8852BE driver waits
//! no more than 1000 ms for one beacon period whatever it is given.

use nonos_wifi_core::rsn::Cipher;
use nonos_wifi_core::softmac::{beacon_interval, Association};

const PORT: &str = include_str!("../../../capsule_driver_rtl8852be/src/mac/port.rs");
const HDR: usize = 24;

#[test]
fn every_advertised_interval_is_kept_within_a_second() {
    for advertised in 0..=u16::MAX {
        let kept = beacon_interval(advertised);
        assert!((1..=1000).contains(&kept), "{advertised}");
        assert_eq!(kept == advertised, (1..=1000).contains(&advertised), "{advertised}");
    }
}

#[test]
fn an_association_keeps_the_clamped_interval() {
    let resp = vec![0u8; HDR + 6];
    for (advertised, kept) in [(0xFFFFu16, 100u16), (0, 100), (1001, 100), (1000, 1000), (102, 102)] {
        let mut beacon = vec![0u8; HDR + 12];
        beacon[HDR + 8..HDR + 10].copy_from_slice(&advertised.to_le_bytes());
        let a = Association::parse(&resp, &beacon, Cipher::Ccmp128).expect("an association");
        assert_eq!(a.beacon_int, kept, "{advertised}");
    }
}

#[test]
fn the_driver_waits_at_most_one_capped_beacon_period() {
    assert!(PORT.contains("const MAX_BEACON_WAIT_MS: u16 = 1000;"));
    assert!(PORT.contains("delay_ms(u64::from(beacon_int.clamp(1, MAX_BEACON_WAIT_MS)) + 1);"));
    assert!(!PORT.contains("delay_ms(beacon_int as u64 + 1)"));
}
