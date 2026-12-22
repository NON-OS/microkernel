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

//! Any bytes as a data frame a station hears while it joins, read by the
//! handshake of the gen3 join as it ships (`join/exchange/eapol.rs`): a
//! payload is taken only from an unprotected data frame the access point
//! sent to this station, and it is the bytes after the frame's header and
//! its LLC/SNAP EAPOL type; a frame this station builds for the access point
//! is never taken back as one sent to it.

#![no_main]

extern crate alloc;

use libfuzzer_sys::fuzz_target;
use nonos_wifi_core::dot11::ccmp::view;

#[path = "../../../capsule_driver_iwlwifi/src/firmware/gen3/join/exchange/eapol.rs"]
mod eapol;

fuzz_target!(|data: &[u8]| {
    // A flag, the two addresses, then the frame; the flag's low bit puts the
    // addresses in the frame, so the fuzzer reaches the body without
    // guessing twelve bytes first.
    let Some((&flag, rest)) = data.split_first() else { return };
    let Some((addrs, body)) = rest.split_first_chunk::<12>() else { return };
    let us: [u8; 6] = addrs[..6].try_into().unwrap();
    let bssid: [u8; 6] = addrs[6..].try_into().unwrap();
    let mut owned = body.to_vec();
    if flag & 1 == 1 && owned.len() >= 16 {
        owned[4..10].copy_from_slice(&us);
        owned[10..16].copy_from_slice(&bssid);
    }
    // The next bit makes it a data frame from the access point carrying the
    // EAPOL type, its protected bit left to the input.
    if flag & 2 == 2 && owned.len() >= 32 {
        owned[0] = 0x08;
        owned[1] = owned[1] & 0x40 | 0x02;
        owned[24..32].copy_from_slice(&[0xAA, 0xAA, 0x03, 0, 0, 0, 0x88, 0x8E]);
    }
    let frame = &owned[..];
    if let Some(p) = eapol::eapol_payload(frame, &us, &bssid) {
        let v = view(frame).expect("a frame taken has a header");
        assert_eq!((v.fc >> 2) & 3, 2, "a payload from a frame that is not data");
        assert_eq!(v.fc & 0x0300, 0x0200, "a payload not from the access point");
        assert_eq!(v.fc & 0x4000, 0, "a payload from a protected frame");
        assert!(frame[4..10] == us && frame[10..16] == bssid, "a frame for another station");
        let body = &frame[v.hdr_len..];
        assert!(body[..6] == [0xAA, 0xAA, 0x03, 0, 0, 0] && body[6..8] == [0x88, 0x8E]);
        assert_eq!(p, &body[8..], "the payload is the rest of the frame");
    }
    if let Some(sent) =
        eapol::eapol_frame(frame, us, bssid, u16::from_le_bytes([addrs[0], addrs[1]]))
    {
        assert_eq!(eapol::eapol_payload(&sent, &us, &bssid), None, "its own frame read back");
    }
});
