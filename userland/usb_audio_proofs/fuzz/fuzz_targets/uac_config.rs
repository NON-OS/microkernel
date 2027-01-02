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

//! Any bytes as the configuration descriptors a USB audio device presents,
//! through the driver's own reader mounted by usb_audio_proofs: a stream it
//! picks to play is a UAC1 or UAC2 setting the descriptors name, on an OUT
//! endpoint, and the packets it plans for one never exceed what the
//! endpoint takes a service interval: a transaction, and at high speed the
//! transactions bits 12:11 of its size add (USB 2.0 9.6.6). A configuration
//! it plays is never named as one with no stream it can use.

#![no_main]

use libfuzzer_sys::fuzz_target;
use usb_audio_proofs::uac::{clock, outputs, playback, timing, unplayable};

/// The bytes an endpoint of size field `max_packet` takes a service
/// interval at port speed `speed`, read here from the USB rule and not from
/// the driver: bits 10:0 a transaction, and at high speed (3) bits 12:11
/// the transactions added.
fn takes(speed: u8, max_packet: u16) -> u32 {
    let added = if speed == 3 { u32::from(max_packet >> 11 & 3) } else { 0 };
    u32::from(max_packet & 0x7ff) * (added + 1)
}

fn named(config: &[u8], interface: u8, alt: u8) -> bool {
    let mut at = 0;
    while let Some(&len) = config.get(at) {
        let d = &config[at..(at + usize::from(len)).min(config.len())];
        if len >= 9 && d.len() >= 9 && d[1] == 4 && d[2] == interface && d[3] == alt {
            return true;
        }
        if len == 0 {
            return false;
        }
        at += usize::from(len);
    }
    false
}

fuzz_target!(|data: &[u8]| {
    let Some((&speed, config)) = data.split_first() else { return };
    let _ = outputs(config);
    let refused = unplayable(&[config]);
    assert!(!refused || playback(config).is_none(), "a device it plays is named unplayable");
    if let Some(s) = playback(config) {
        assert!(s.version == 1 || s.version == 2, "a UAC1 or UAC2 setting");
        assert!(s.ep_address & 0x80 == 0, "it plays through an OUT endpoint");
        assert!(named(config, s.interface, s.alt), "a setting the descriptors name");
        let _ = clock(config, s.terminal);
        if let Some(t) = timing(speed % 6, s.b_interval, s.max_packet, s.channels) {
            assert!(
                t.packets > 0 && u32::from(t.packet_bytes) <= takes(speed % 6, s.max_packet),
                "never past the endpoint"
            );
        }
    }
});
