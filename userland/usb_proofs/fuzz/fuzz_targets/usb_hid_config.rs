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

//! Any bytes as the configuration descriptor a USB device answers with. The
//! walk never panics; a configuration it accepts names its own total length
//! within the bytes; it binds at most MAX_HID_BINDINGS endpoints, and each
//! is an interrupt IN endpoint other than endpoint 0, with a polling
//! interval, a packet size of at most 2047 bytes, and an endpoint record of
//! that address in the bytes. The header reads beside it, the total
//! length, the configuration value and whether the device is a hub, are
//! there only with a configuration header and read nothing past the bytes.

#![no_main]

use libfuzzer_sys::fuzz_target;
use usb_proofs::descriptors::config::{configuration_value, is_hub, total_length};
use usb_proofs::descriptors::hid_bindings;
use usb_proofs::usb_hid_wire::MAX_HID_BINDINGS;

/// Whether an endpoint record (bDescriptorType 5) naming `address` sits in
/// the first `total` bytes.
fn names_endpoint(raw: &[u8], total: usize, address: u8) -> bool {
    raw[..total].windows(3).any(|w| w[1] == 0x05 && w[2] == address)
}

fuzz_target!(|raw: &[u8]| {
    let header = raw.len() >= 9 && raw[1] == 0x02;
    assert_eq!(total_length(raw).is_some(), header);
    assert_eq!(configuration_value(raw), header.then(|| raw[5]));
    assert!(!is_hub(raw) || header, "a hub without a configuration header");
    let Ok(bindings) = hid_bindings(raw) else { return };
    let total = usize::from(u16::from_le_bytes([raw[2], raw[3]]));
    assert!(raw.len() >= 9 && (9..=raw.len()).contains(&total));
    assert!(bindings.len() <= MAX_HID_BINDINGS);
    for b in &bindings {
        assert!(b.endpoint_address & 0x80 != 0 && b.endpoint_address & 0x0f != 0);
        assert!(b.interval != 0 && b.max_packet_size <= 0x7ff);
        assert!(names_endpoint(raw, total, b.endpoint_address));
    }
});
