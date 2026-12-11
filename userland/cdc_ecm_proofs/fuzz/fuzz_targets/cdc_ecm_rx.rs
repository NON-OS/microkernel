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

//! Bulk IN transfers as the device ends them, of any length, idle looks
//! and errors among them, through the recv of the driver on a bound device.
//! Never a panic; a frame handed up is the leading bytes of the transfer,
//! an Ethernet header to a full frame long and within the buffer of the caller,
//! from a transfer that ended short and did not follow one that filled
//! the buffer; every other transfer gives nothing (CDC ECM 1.2, 3.3.1).

#![no_main]

use std::cell::RefCell;

use cdc_ecm_proofs::device::qemu;
use cdc_ecm_proofs::ecm::link::{Ecm, RX_LEN};
use libfuzzer_sys::fuzz_target;
use nonos_usbnet::mock::MockBus;
use nonos_usbnet::nic::{ETH_FRAME_MAX, ETH_HEADER};
use nonos_usbnet::xhci::{E_IO, E_PIPE};
use nonos_usbnet::Nic;

const UNTOUCHED: u8 = 0xA5;

thread_local! {
    /// Bound once; each input first ends whatever transfer the last left.
    static NIC: RefCell<(MockBus, Ecm<MockBus>)> = RefCell::new(qemu());
}

/// What the bus hands the driver for one look at the IN pipe.
type Look = Result<Option<Vec<u8>>, i32>;

fn look(step: &[u8]) -> Look {
    let len = u16::from_le_bytes([step[1], step[2]]) as usize % (RX_LEN + 64);
    match step[0] & 3 {
        0 => Ok(None),
        1 => Err(if step[0] & 4 == 0 { E_PIPE } else { E_IO }),
        _ => Ok(Some((0..len).map(|i| (i as u8) ^ step[0]).collect())),
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&[lo, hi], steps)) = data.split_first_chunk::<2>() else { return };
    let room = u16::from_le_bytes([lo, hi]) as usize % (ETH_FRAME_MAX + 64);
    NIC.with(|n| {
        let (bus, nic) = &mut *n.borrow_mut();
        // A zero-length transfer ends any transfer still under way.
        bus.0.borrow_mut().bulk_in.push_back(Ok(Some(Vec::new())));
        assert_eq!(nic.recv(&mut [0u8; ETH_FRAME_MAX]), Ok(None));
        let mut overrun = false;
        for step in steps.chunks_exact(3).take(64) {
            let t = look(step);
            bus.0.borrow_mut().bulk_in.push_back(t.clone());
            let mut out = vec![UNTOUCHED; room];
            let got = nic.recv(&mut out);
            let bytes = match t {
                Ok(None) => {
                    assert_eq!(got, Ok(None));
                    continue;
                }
                Err(e) => {
                    assert_eq!(got, Err(e), "the bus's error not passed up");
                    continue;
                }
                Ok(Some(bytes)) => bytes,
            };
            let n = bytes.len().min(RX_LEN);
            let (ended, was) = (n < RX_LEN, overrun);
            overrun = !ended;
            let frame = match n {
                _ if was || !ended => None,
                n if n < ETH_HEADER => None,
                n if n <= ETH_FRAME_MAX => Some(n),
                n if n == ETH_FRAME_MAX + 1 => Some(ETH_FRAME_MAX),
                _ => None,
            };
            match got {
                Ok(Some(len)) => {
                    assert_eq!(Some(len), frame, "{n}-byte transfer after overrun {was}");
                    assert!((ETH_HEADER..=ETH_FRAME_MAX).contains(&len) && len <= room);
                    assert_eq!(out[..len], bytes[..len], "bytes not the transfer's own");
                    assert!(out[len..].iter().all(|&b| b == UNTOUCHED));
                }
                Ok(None) => {
                    assert!(frame.is_none_or(|len| len > room), "a frame that fits was dropped");
                    assert!(out.iter().all(|&b| b == UNTOUCHED), "a dropped frame was copied");
                }
                Err(e) => panic!("recv failed with {e} on a transfer that arrived"),
            }
        }
        assert!(bus.0.borrow().bulk_in.is_empty());
        // The halts cleared are recorded; the record of one input is not kept.
        bus.0.borrow_mut().calls.clear();
    });
});
