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
//! endpoint takes. A configuration it plays is never named as one with no
//! stream it can use.

#![no_main]

use libfuzzer_sys::fuzz_target;
use usb_audio_proofs::uac::{clock, outputs, playback, timing, unplayable};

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
                t.packets > 0 && t.packet_bytes <= s.max_packet & 0x7ff,
                "never past the endpoint"
            );
        }
    }
});
