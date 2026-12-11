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

//! A bulk IN transfer as the AX88179 frames it, any bytes at all: read by
//! the rx_header of the driver::parse, then handed up by its recv on a
//! bound chip. Never a panic; the frames are those of the model written
//! from the parser of Linux, each after its pad, before the table and the
//! trailer, an Ethernet header to a full frame long, at most SPANS_MAX of
//! them, none from a trailer that lies; recv hands up each that fits the
//! caller buffer byte for byte, and nothing from a transfer that filled
//! the buffer without ending.

#![no_main]

use std::cell::RefCell;

use ax88179_proofs::ax::link::{Ax, RX_LEN, SPANS_MAX};
use ax88179_proofs::ax::rx_header::{parse, PAD};
use ax88179_proofs::harness::{bound, Shared};
use ax88179_proofs::rx_model::model;
use libfuzzer_sys::fuzz_target;
use nonos_usbnet::mock::MockBus;
use nonos_usbnet::nic::{ETH_FRAME_MAX, ETH_HEADER};
use nonos_usbnet::Nic;

const UNTOUCHED: u8 = 0xA5;

thread_local! {
    /// Bound once; each input first ends whatever transfer the last left.
    static NIC: RefCell<(MockBus, Ax<MockBus>, Shared)> = RefCell::new(bound());
}

/// The frames of `t` as the parser of the driver reads them, held to the model
/// and to the bounds the framing gives.
fn frames(t: &[u8]) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let tally = parse(t, &mut spans, SPANS_MAX);
    let got: Vec<_> = spans.iter().map(|s| (s.at as usize, s.len as usize)).collect();
    assert_eq!(got, model(t), "{} bytes: the parser and the model differ", t.len());
    assert!(got.len() <= SPANS_MAX && (!tally.lie || got.is_empty()));
    let table = t.len().checked_sub(2).map_or(0, |e| u16::from_le_bytes([t[e], t[e + 1]]));
    for &(at, len) in &got {
        assert!(at >= PAD && at + len <= table as usize, "({at}, {len}) outside the frames");
        assert!((ETH_HEADER..=ETH_FRAME_MAX).contains(&len), "({at}, {len}) not a frame's length");
    }
    got
}

fuzz_target!(|data: &[u8]| {
    let Some((&[pick, lo, hi], rest)) = data.split_first_chunk::<3>() else { return };
    let room = u16::from_le_bytes([lo, hi]) as usize % (ETH_FRAME_MAX + 64);
    let mut t = rest.to_vec();
    if pick & 1 != 0 {
        // A transfer that fills the buffer has not ended: none of it is read.
        t.resize(RX_LEN, pick);
    }
    let spans = frames(&t);
    NIC.with(|n| {
        let (bus, ax, _) = &mut *n.borrow_mut();
        // A zero-length transfer ends any transfer still under way.
        bus.0.borrow_mut().bulk_in.push_back(Ok(Some(Vec::new())));
        assert_eq!(ax.recv(&mut [0u8; ETH_FRAME_MAX]), Ok(None));
        bus.0.borrow_mut().bulk_in.push_back(Ok(Some(t.clone())));
        let want = if t.len() < RX_LEN { spans } else { Vec::new() };
        for (at, len) in want {
            let mut out = vec![UNTOUCHED; room];
            let got = ax.recv(&mut out);
            if len > room {
                assert_eq!(got, Ok(None), "a frame past the caller's buffer handed up");
                assert!(out.iter().all(|&b| b == UNTOUCHED));
                continue;
            }
            assert_eq!(got, Ok(Some(len)));
            assert_eq!(out[..len], t[at..at + len], "bytes not the frame's own");
            assert!(out[len..].iter().all(|&b| b == UNTOUCHED));
        }
        assert_eq!(ax.recv(&mut vec![UNTOUCHED; room]), Ok(None), "more than the transfer held");
        assert!(bus.0.borrow().bulk_in.is_empty());
    });
});
