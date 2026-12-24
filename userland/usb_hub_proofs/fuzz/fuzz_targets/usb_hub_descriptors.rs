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

//! Any bytes as what a hub answers: its hub class descriptor, read as a
//! USB 2 hub's and a SuperSpeed hub's, and its configuration descriptor,
//! walked for the status change endpoint; and any speed and first byte as
//! a child's bMaxPacketSize0. Nothing panics or reads past the bytes. A hub
//! descriptor is taken only with its type, a port, and a length that holds
//! DeviceRemovable; its ports are capped at 15 and its power-on time is
//! never under 100 ms. A status endpoint is an interrupt IN endpoint of a
//! hub interface with a size of 1 to 1024 and a polling interval, named by
//! an endpoint record in the bytes. Endpoint 0 has one of the sizes the
//! speed allows, or none.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_usb_hub::{ep0_size, parse_hub_descriptor, status_endpoint, DT_HUB, DT_SS_HUB};

fn hub_descriptor(raw: &[u8], superspeed: bool) {
    let Some(d) = parse_hub_descriptor(raw, superspeed) else { return };
    let want = if superspeed { DT_SS_HUB } else { DT_HUB };
    assert!(raw.len() >= 7 && raw[1] == want);
    let named = raw[2];
    let least = if superspeed { 12 } else { 7 + (named as usize + 1).div_ceil(8) };
    assert!(named != 0 && raw[0] as usize >= least, "{raw:?}");
    assert_eq!((d.ports_named, d.ports), (named, named.min(15)));
    assert!(d.power_on_ms >= 100 && d.think_time <= 3);
    assert!(!superspeed || d.think_time == 0);
}

fn status(raw: &[u8]) {
    let Some(e) = status_endpoint(raw) else { return };
    assert!(e.address & 0x80 != 0 && (1..=1024).contains(&e.max_packet) && e.interval != 0);
    let named = raw.windows(4).any(|w| w[1] == 0x05 && w[2] == e.address && w[3] & 0x3 == 0x3);
    assert!(named, "no endpoint record for {:#x}", e.address);
}

fn ep0(speed: u8, b: u8) {
    if let Some(size) = ep0_size(speed, b) {
        assert!(matches!(size, 8 | 16 | 32 | 64 | 512), "{size}");
        assert!(size == 512 || size == u16::from(b));
    }
}

fuzz_target!(|raw: &[u8]| {
    hub_descriptor(raw, false);
    hub_descriptor(raw, true);
    status(raw);
    if let [speed, b, ..] = *raw {
        ep0(speed, b);
    }
});
