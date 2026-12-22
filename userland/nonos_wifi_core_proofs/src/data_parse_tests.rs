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

//! A received data MPDU to the Ethernet frame it carries, as the receive
//! path reads one after decryption: the LLC/SNAP shim checked and dropped,
//! the ethertype and payload after it, the addresses by the DS bits, the
//! QoS header's two octets passed over, and on a frame a hardware-CCMP chip
//! decrypted, the CCMP header left in place passed over too. Software
//! CCMP round trips at a packet number that uses all 48 bits. An element
//! written into a frame is refused past 255 octets or the buffer's end.

use nonos_wifi_core::dot11::data::{parse_data, protect, unprotect};
use nonos_wifi_core::dot11::mgmt::probe_request;

const AP: [u8; 6] = [0x02, 0x11, 0x22, 0x33, 0x44, 0x55];
const STA: [u8; 6] = [0x02, 0xaa, 0xbb, 0xcc, 0xdd, 0xee];
const PEER: [u8; 6] = [0x02, 0x01, 0x02, 0x03, 0x04, 0x05];
const SNAP: [u8; 6] = [0xaa, 0xaa, 0x03, 0x00, 0x00, 0x00];

/// A data MPDU with frame control `fc`, addresses `a`, then `extra`
/// octets (QoS control, a CCMP header), the shim, IPv4 and a payload.
fn mpdu(fc: [u8; 2], a: [[u8; 6]; 3], extra: &[u8]) -> Vec<u8> {
    let mut f = [&fc[..], &[0, 0], &a[0], &a[1], &a[2], &[0x10, 0]].concat();
    f.extend_from_slice(extra);
    f.extend_from_slice(&SNAP);
    f.extend([0x08, 0x00, 0x45, 0x00, 0x01, 0x02]);
    f
}

fn eth(da: [u8; 6], sa: [u8; 6]) -> Vec<u8> {
    [&da[..], &sa, &[0x08, 0x00, 0x45, 0x00, 0x01, 0x02]].concat()
}

#[test]
fn from_ds_and_to_ds_frames_name_their_ends() {
    let down = mpdu([0x08, 0x02], [STA, AP, PEER], &[]);
    assert_eq!(parse_data(&down), Some(eth(STA, PEER)), "FromDS: addr1 to, addr3 from");
    let up = mpdu([0x08, 0x01], [AP, STA, PEER], &[]);
    assert_eq!(parse_data(&up), Some(eth(PEER, STA)), "ToDS: addr3 to, addr2 from");
}

#[test]
fn a_qos_frame_and_a_hardware_decrypted_one_are_read_past_their_headers() {
    let qos = mpdu([0x88, 0x02], [STA, AP, PEER], &[0x05, 0x00]);
    assert_eq!(parse_data(&qos), Some(eth(STA, PEER)));
    let ccmp = [0x01, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00, 0x00];
    let hw = mpdu([0x88, 0x42], [STA, AP, PEER], &[&[0x05, 0x00][..], &ccmp].concat());
    assert_eq!(parse_data(&hw), Some(eth(STA, PEER)), "Protected, CCMP header in place");
}

#[test]
fn a_body_without_the_shim_or_too_short_is_refused() {
    let mut bare = mpdu([0x08, 0x02], [STA, AP, PEER], &[]);
    bare[24] = 0xab;
    assert_eq!(parse_data(&bare), None, "no LLC/SNAP");
    let whole = mpdu([0x08, 0x02], [STA, AP, PEER], &[]);
    assert_eq!(parse_data(&whole[..24 + 7]), None, "a shim without its ethertype");
}

#[test]
fn a_frame_round_trips_at_a_48_bit_packet_number() {
    let plain = mpdu([0x08, 0x02], [STA, AP, PEER], &[]);
    let tk = [0x42; 16];
    let sealed = protect(&plain, 0xfe01_0203_0405, &tk).expect("protected");
    let back = unprotect(&sealed, &tk).expect("the MIC holds");
    assert_eq!(parse_data(&back), Some(eth(STA, PEER)));
}

#[test]
fn an_element_past_255_octets_or_the_buffer_is_refused() {
    let mut out = [0u8; 600];
    assert!(probe_request(&mut out, STA, &[b'a'; 255], &[0x82], 0).is_some());
    assert_eq!(probe_request(&mut out, STA, &[b'a'; 256], &[0x82], 0), None);
    let mut small = [0u8; 30];
    assert_eq!(probe_request(&mut small, STA, b"net", &[0x82], 0), None, "rates past the end");
}
