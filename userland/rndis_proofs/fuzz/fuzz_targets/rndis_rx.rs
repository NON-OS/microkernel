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

//! Any bytes as what an RNDIS device sends its driver, through the driver's
//! own source mounted by rndis_proofs: every frame found in a bulk transfer
//! lies inside it, after its message's header and in order, and is an
//! Ethernet frame's length; a frame the driver wraps is found again whole;
//! and a status or keepalive is taken only when its length holds.

#![no_main]

use std::collections::VecDeque;

use libfuzzer_sys::fuzz_target;
use nonos_usbnet::nic::{ETH_FRAME_MAX, ETH_HEADER};
use rndis_proofs::rndis::batch::frames;
use rndis_proofs::rndis::from_device::{from_device, FromDevice};
use rndis_proofs::rndis::message::le32;
use rndis_proofs::rndis::packet::{wrap, PACKET_HDR};

fn transfer(t: &[u8]) {
    let mut q = VecDeque::new();
    frames(t, &mut q);
    let mut last = 0;
    for r in q {
        assert!(
            r.start >= last + PACKET_HDR && r.end <= t.len(),
            "a frame lies inside its transfer"
        );
        assert!((ETH_HEADER..=ETH_FRAME_MAX).contains(&r.len()));
        last = r.end;
    }
}

fn round(frame: &[u8], mps: u16) {
    let mut out = vec![0u8; PACKET_HDR + frame.len() + 1];
    let n = wrap(frame, mps, &mut out);
    let mut q = VecDeque::new();
    assert_eq!(frames(&out[..n], &mut q), 0);
    let r = q.pop_front().expect("a wrapped frame is found again");
    assert_eq!(&out[r], frame);
    assert!(q.is_empty());
}

fuzz_target!(|data: &[u8]| {
    let Some((h, b)) = data.split_first_chunk::<3>() else { return };
    match h[0] % 3 {
        0 => transfer(b),
        1 => {
            let n = ETH_HEADER
                + usize::from(u16::from_le_bytes([h[1], h[2]])) % (ETH_FRAME_MAX - ETH_HEADER + 1);
            let frame: Vec<u8> =
                b.iter().copied().cycle().take(n).chain(core::iter::repeat(0)).take(n).collect();
            round(&frame, u16::from(h[1]) * 8);
        }
        _ => {
            let len = le32(b, 4).unwrap_or(0) as usize;
            match from_device(b) {
                FromDevice::Other => {}
                _ => assert!(
                    len <= b.len() && len >= 12,
                    "a message is taken only when its length holds"
                ),
            }
        }
    }
});
