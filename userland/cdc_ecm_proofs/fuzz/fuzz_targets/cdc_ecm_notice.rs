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
//! short, oversized, foreign or malformed one counted. The endpoint may
//! fail, GET_STATUS too, and the device go for good at any step: a look
//! fails only when GET_STATUS goes unanswered, it is asked only when the
//! endpoint failed, is not there, or is silent after a failed look, and the
//! row of failures the service counts is ended by an answer and nothing else.

#![no_main]

use cdc_ecm_proofs::device::{bound, ASKED};
use cdc_ecm_proofs::ecm::notice::{notice, Notice};
use libfuzzer_sys::fuzz_target;
use nonos_usbnet::nnet::Stats;
use nonos_usbnet::qemu_usb_net::MAC_STRING;
use nonos_usbnet::run::LOST_AFTER;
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
    let (mut there, mut stats) = (There::default(), Stats::default());
    assert!(nic.link_up(), "up from bind until the device says down");

    for _ in 0..16 {
        let Some((&[ctl, state, kind, value, blen], rest)) = steps.split_first_chunk::<5>() else {
            break;
        };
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
        there.step(state);
        there.set(&bus);
        for _ in 0..7 {
            assert_eq!(nic.look(), None, "nothing asked before the eighth look");
        }
        let waiting = bus.0.borrow().notices.len();
        assert_eq!(waiting, usize::from(sent), "looked at before its eighth tick");
        let came = armed.filter(|_| !there.endpoint_fails).map(|_| sent);
        let (said, asked) = there.look(came);
        let got = nic.look();
        assert_eq!(got, said, "a look fails only on a device that does not answer");
        assert_eq!(bus.0.borrow_mut().calls.drain(..).count(), asked, "asked only in doubt");
        if let Some(r) = got {
            stats.ticked(r);
        }
        assert_eq!(stats.unanswered(), there.row, "the row ended by an answer alone");
        let waiting = bus.0.borrow_mut().notices.drain(..).count();
        assert_eq!(
            waiting,
            usize::from(sent && came.is_none()),
            "the eighth tick looks, if it can"
        );
        if let (Some(armed), Some(true)) = (armed, came) {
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
    if there.gone {
        (0..8 * LOST_AFTER).filter_map(|_| nic.look()).for_each(|r| stats.ticked(r));
        assert!(stats.unanswered() >= LOST_AFTER, "a device that is gone is found gone");
    }
});
