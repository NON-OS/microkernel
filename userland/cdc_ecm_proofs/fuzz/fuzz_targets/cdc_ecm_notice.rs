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

//! What a CDC-ECM device sends on its notification endpoint, of any length
//! and shape, read by the driver ecm/notice.rs `notice` for any
//! interface and by ecm/watch.rs on the clock of the frame service, on QEMU
//! usb-net bound with any interrupt wMaxPacketSize. Never a panic; every
//! notification read as the model says; one look in eight ticks, at most one
//! packet of the endpoint, none without a sound endpoint; the link moves
//! only on a well-formed NETWORK_CONNECTION to the bound interface; every
//! short, oversized, foreign or malformed one counted.

#![no_main]

use cdc_ecm_proofs::device::{bound, ASKED};
use cdc_ecm_proofs::ecm::notice::{notice, Notice};
use libfuzzer_sys::fuzz_target;
use nonos_usbnet::qemu_usb_net::MAC_STRING;
use nonos_usbnet::Nic;

/// Where the ECM configuration of QEMU holds the interrupt IN endpoint
/// wMaxPacketSize, and the communications interface it belongs to.
const NOTIFY_MPS: usize = 45;
const COMM: u8 = 0;
/// The longest body a step gives a notification.
const BODY_MAX: usize = 24;

#[path = "cdc_ecm_notice_model.rs"]
mod cdc_ecm_notice_model;
use cdc_ecm_notice_model::*;

fuzz_target!(|data: &[u8]| {
    let Some((&[lo, hi, comm], mut steps)) = data.split_first_chunk::<3>() else { return };
    let mps = u16::from_le_bytes([lo, hi]);
    let at_mps = |c: &mut Vec<u8>| c[NOTIFY_MPS..NOTIFY_MPS + 2].copy_from_slice(&[lo, hi]);
    let (bus, mut nic) = bound(at_mps, &MAC_STRING).expect("bound whatever its endpoint says");
    // The claims one bind asks for are not kept from input to input.
    ASKED.with(|a| a.borrow_mut().clear());
    let armed = sound(mps).then(|| armed_for(mps));
    let (mut link, mut bad) = (true, 0);
    assert!(nic.link_up(), "up from bind until the device says down");

    for _ in 0..16 {
        let Some((&[ctl, kind, value, blen], rest)) = steps.split_first_chunk::<4>() else { break };
        let (body, rest) = rest.split_at((usize::from(blen) % (BODY_MAX + 1)).min(rest.len()));
        steps = rest;
        // The reader alone, to any interface, on shaped bytes and raw ones.
        let to_any = shaped(ctl, kind, value, comm, body);
        assert_eq!(notice(&to_any, comm), documented(&to_any, comm), "{to_any:02x?} to {comm}");
        assert_eq!(notice(body, comm), documented(body, comm), "{body:02x?} to {comm}");

        let n = shaped(ctl, kind, value, COMM, body);
        let sent = ctl & 1 == 0;
        if sent {
            bus.0.borrow_mut().notices.push_back(n.clone());
        }
        for _ in 0..7 {
            nic.tick().expect("a look never fails the service");
        }
        let waiting = bus.0.borrow().notices.len();
        assert_eq!(waiting, usize::from(sent), "looked at before its eighth tick");
        nic.tick().expect("a look never fails the service");
        let waiting = bus.0.borrow_mut().notices.drain(..).count();
        let Some(armed) = armed else {
            assert_eq!(waiting, usize::from(sent), "an unsound endpoint is never polled");
            continue;
        };
        assert_eq!(waiting, 0, "the eighth tick looks");
        if sent {
            // One packet of the endpoint is all a look takes.
            match documented(&n[..n.len().min(armed)], COMM) {
                Some(Notice::Link(up)) => link = up,
                Some(Notice::Speed | Notice::Other) => {}
                None => bad += 1,
            }
        }
        assert_eq!(nic.link_up(), link, "the link only from a well-formed notification");
        assert_eq!(nic.counts.notices, bad, "every notification let go is counted");
    }
});
