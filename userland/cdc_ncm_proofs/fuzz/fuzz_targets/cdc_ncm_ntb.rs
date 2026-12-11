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

//! An NTB as the device sends it, any bytes at all: walked by the driver
//! own ntb_in::datagrams, then handed up through its recv on a bound
//! device. Never a panic; every datagram taken lies whole inside the block
//! the header gives, past index 0, at least an Ethernet header long, from
//! a header of the negotiated format, and never more than MAX_DATAGRAMS of
//! them; recv hands up exactly those that fit the buffer of the caller, in
//! order, byte for byte, and then nothing.

#![no_main]

use std::cell::RefCell;
use std::collections::VecDeque;

use cdc_ncm_proofs::device::Dev;
use cdc_ncm_proofs::ncm::link::Ncm;
use cdc_ncm_proofs::ncm::ntb_in::{datagrams, MAX_DATAGRAMS};
use cdc_ncm_proofs::ncm::{bind, format};
use cdc_ncm_proofs::spec::ntb_params;
use libfuzzer_sys::fuzz_target;
use nonos_usbnet::mock::{drawn, MockBus};
use nonos_usbnet::nic::ETH_HEADER;
use nonos_usbnet::{Bind, Nic};

const UNTOUCHED: u8 = 0xA5;

/// A device offering `formats`, bound once: bind waits out the device
/// settle time, and every input leaves the queue of the driver empty again.
fn bound(formats: u16) -> (MockBus, Ncm<MockBus>) {
    let mut dev = Dev::ncm(0);
    dev.params = ntb_params(formats, 16384, 16384, (4, 0, 4));
    let bus = dev.bus();
    let Bind::Ours(nic) = bind(bus.clone(), &dev.found(), drawn()) else { panic!("not bound") };
    (bus, nic)
}

thread_local! {
    static NICS: RefCell<[(MockBus, Ncm<MockBus>); 2]> = RefCell::new([bound(1), bound(3)]);
}

/// The datagrams of `raw` as read for `rx_max` and `ntb32`, each held to
/// what NCM 1.0 section 3 and the bound allow of the driver.
fn walked(raw: &[u8], rx_max: usize, ntb32: bool) -> Vec<(usize, usize)> {
    let mut q = VecDeque::new();
    datagrams(raw, rx_max, ntb32, &mut q);
    assert!(q.len() <= MAX_DATAGRAMS, "{} datagrams queued", q.len());
    if q.is_empty() {
        return Vec::new();
    }
    let f = match u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]) {
        s if s == format::NTB16.nth_sign => &format::NTB16,
        s if ntb32 && s == format::NTB32.nth_sign => &format::NTB32,
        _ => panic!("datagrams from a header that is no NTH of this device"),
    };
    assert_eq!(u16::from_le_bytes([raw[4], raw[5]]) as usize, f.nth_len);
    let end = match f.field(raw, 8).expect("a block length") {
        0 => raw.len(),
        n => n,
    };
    assert!(end <= raw.len() && end <= rx_max, "a block past the transfer or rx_max");
    for &(at, len) in &q {
        assert!(at != 0 && len >= ETH_HEADER, "({at}, {len}) taken");
        assert!(at.checked_add(len).is_some_and(|e| e <= end), "({at}, {len}) past the block");
    }
    q.into_iter().collect()
}

fuzz_target!(|data: &[u8]| {
    let Some((&[pick, lo, hi], raw)) = data.split_first_chunk::<3>() else { return };
    let ntb32 = pick & 1 != 0;
    let size = u16::from_le_bytes([lo, hi]) as usize;
    walked(raw, 2048 + size % 2049, ntb32);
    let room = size % 2049;
    NICS.with(|n| {
        let (bus, nic) = &mut n.borrow_mut()[ntb32 as usize];
        assert_eq!(nic.ntb32, ntb32, "the device's offer of NTB32 not taken as given");
        let got = &raw[..raw.len().min(nic.rx_max)];
        let mut want = walked(got, nic.rx_max, ntb32).into_iter().filter(|d| d.1 <= room);
        bus.0.borrow_mut().bulk_in.push_back(Ok(Some(raw.to_vec())));
        for _ in 0..=MAX_DATAGRAMS {
            let mut out = vec![UNTOUCHED; room];
            match nic.recv(&mut out) {
                Ok(Some(n)) => {
                    let (at, len) = want.next().expect("a datagram the block does not hold");
                    assert_eq!(n, len);
                    assert_eq!(out[..n], got[at..at + len], "bytes not the datagram's own");
                    assert!(out[n..].iter().all(|&b| b == UNTOUCHED));
                }
                Ok(None) => break,
                Err(e) => panic!("recv failed with {e} on a transfer that arrived"),
            }
        }
        assert_eq!(want.next(), None, "a datagram that fits was not handed up");
        assert!(bus.0.borrow().bulk_in.is_empty());
    });
});
