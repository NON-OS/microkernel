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

//! Any bytes as a UART line from a controller, read three ways. The H4
//! reader hands back only packets their header can state within the bound
//! for their indicator, and once it refuses one it refuses every take after.
//! SLIP gives frames no longer than FRAME_MAX, and a frame that opens as a
//! Three-wire packet builds back to the same octets. A Three-wire side fed
//! the line keeps no payload past the length field and no more packets in
//! flight than its window. Nothing panics.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_bt_hci::uart::h4::kind::shape;
use nonos_bt_hci::uart::h4::H4Reader;
use nonos_bt_hci::uart::h5::header::PAYLOAD_MAX;
use nonos_bt_hci::uart::h5::{build, open, Deslip, FRAME_MAX, H5, OURS};

fn h4(acl_max: u16, line: &[u8]) {
    let mut r = H4Reader::new(acl_max);
    let mut lost = false;
    for chunk in line.chunks(7) {
        r.push(chunk);
        loop {
            match r.take() {
                Ok(Some((indicator, packet))) => {
                    assert!(!lost, "a packet after a refusal");
                    let (header, max) = shape(indicator, acl_max).expect("a known indicator");
                    assert!(packet.len() >= header && packet.len() <= max);
                }
                Ok(None) => break,
                Err(_) => {
                    lost = true;
                    break;
                }
            }
        }
    }
}

fn slip(oof: bool, line: &[u8]) {
    let mut d = Deslip::default();
    d.oof = oof;
    for &b in line {
        let Some(frame) = d.push(b) else { continue };
        assert!(frame.len() <= FRAME_MAX);
        if let Ok((h, payload)) = open(&frame) {
            assert!(payload.len() <= PAYLOAD_MAX);
            assert_eq!(build(h, payload).as_deref(), Some(&frame[..]), "built back whole");
        }
    }
}

fn three_wire(line: &[u8]) {
    let mut side = H5::default();
    for (now, chunk) in line.chunks(16).enumerate() {
        side.feed(chunk, now as u64);
        while side.poll_out(now as u64, 10).is_some() {}
        let _ = side.send(1, chunk);
        assert!(side.unacked() <= usize::from(OURS.window));
        assert!(side.inbox.iter().all(|(_, p)| p.len() <= PAYLOAD_MAX));
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&[a, b], line)) = data.split_first_chunk::<2>() else { return };
    h4(u16::from_le_bytes([a, b]), line);
    slip(a & 1 != 0, line);
    three_wire(line);
});
