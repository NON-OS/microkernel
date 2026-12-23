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
//! Any bytes as what driver.xhci0 answers the HID driver with, through the
//! driver's call and its interrupt IN, control and port status reads as they
//! ship (`xhci/`). A reply is taken only with the magic and version of the
//! wire, and its data length is the payload after the status. A read hands
//! out only a count its data length covers and its output holds, and the
//! bytes it hands out are those after the count in the reply; a send that
//! fails is that, and anything else is a bad response. Each read is driven
//! with an output no longer than its reply holds, as every caller passes.

#![no_main]

extern crate self as nonos_libc;

use libfuzzer_sys::fuzz_target;
use std::cell::RefCell;

mod usb_hid_xhci_model;

#[path = "../../../capsule_driver_usb_hid/src/xhci"]
mod xhci {
    pub mod call;
    pub mod ops;
    pub mod seq;
    pub mod wire;
}

use usb_hid_xhci_model::{call, counted, le32};
use xhci::call::XhciClientError::BadResponse;
use xhci::ops::{control_transfer, interrupt_in, port_status, PortSnapshot, Setup};

thread_local! {
    static REPLY: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
}

/// The libc call: the scripted reply copied in and its length, or a send
/// that failed.
pub fn ipc_call(_: u64, _: &[u8], resp: &mut [u8], _: u64) -> i64 {
    REPLY.with(|r| match &*r.borrow() {
        Some(b) => {
            let n = b.len().min(resp.len());
            resp[..n].copy_from_slice(&b[..n]);
            n as i64
        }
        None => -1,
    })
}

fuzz_target!(|data: &[u8]| {
    let Some(([sel, room], reply)) = data.split_first_chunk::<2>().map(|(k, r)| (*k, r)) else {
        return;
    };
    let reply = (sel & 0x80 == 0).then_some(reply);
    REPLY.with(|r| *r.borrow_mut() = reply.map(<[u8]>::to_vec));
    match sel % 3 {
        0 => {
            let mut out = vec![0u8; usize::from(room) % 65];
            let got = interrupt_in(1, 1, 3, 8, &mut out);
            let (b, head) = call(reply, 24 + 2 + 64);
            let want = head.and_then(|(st, dl)| match st {
                -11 => Ok(None),
                _ => counted(&b, st, dl, 24, 2, out.len()).map(Some),
            });
            assert_eq!(got, want);
            if let Ok(Some(c)) = got {
                assert_eq!(&out[..c], &b[26..26 + c]);
            }
        }
        1 => {
            let mut out = vec![0u8; usize::from(room) * 2 + usize::from(sel & 1)];
            let got = control_transfer(1, 1, Setup::new(0x80, 6, 0x100, 0, 18), &mut out);
            let (b, head) = call(reply, 24 + 2 + 512);
            assert_eq!(got, head.and_then(|(st, dl)| counted(&b, st, dl, 24, 2, out.len())));
            if let Ok(c) = got {
                assert_eq!(&out[..c], &b[26..26 + c]);
            }
        }
        _ => {
            let mut out = [PortSnapshot { port_id: 0, owner: 0, portsc_raw: 0 }; 255];
            let got = port_status(1, &mut out);
            let (b, head) = call(reply, 24 + 4 + 255 * 8);
            let want = head.and_then(|(st, dl)| {
                let count = usize::from(b[24]);
                (st == 0 && dl >= 4 && dl >= 4 + count * 8).then_some(count).ok_or(BadResponse)
            });
            assert_eq!(got, want);
            for (i, p) in out.iter().take(got.unwrap_or(0)).enumerate() {
                let o = 28 + i * 8;
                assert_eq!((p.port_id, p.owner, p.portsc_raw), (b[o], b[o + 1], le32(&b, o + 4)));
            }
        }
    }
});
