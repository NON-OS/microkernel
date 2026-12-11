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

//! the reply of driver.xhci0 to a control transfer in or out, an interrupt IN
//! look, a bulk OUT or an interrupt OUT, any way it may come, read by the
//! the XhciBus of core, the bus every USB NIC driver binds and moves frames
//! through. Never a panic; a request no longer than the buffer of the caller or
//! the op bound, or none for data the op refuses; E_IO for no reply, one
//! short, foreign, for another request, or whose length word lies; the
//! the status of controller passed up (E_AGAIN as nothing yet on a look); a
//! count taken only when the data after it covers it and it fits what was
//! asked for or sent; only those bytes handed over, never past the reply.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_libc::{calls, forget_calls, play};
use usbnet_proofs::xhci::{XhciBus, BULK_MAX, CONTROL_MAX, DATA_AT, E_AGAIN, E_INVAL, E_IO};
use usbnet_proofs::{Bus, Setup};

const UNTOUCHED: u8 = 0xA5;
const SLOT: u8 = 5;
/// An interrupt look and an interrupt OUT report bound.
const NOTIFY_MAX: usize = 64;
const REPORT_MAX: usize = 64;
/// The ops: control, control, interrupt IN, bulk OUT, interrupt OUT.
const OPS: [u16; 5] = [0x000B, 0x000B, 0x000E, 0x0011, 0x0025];
/// Op, flags, room or length, length word, status, cut, setup or DCI.
const HEAD: usize = 20;

#[path = "usbnet_xhci_replies_model.rs"]
mod usbnet_xhci_replies_model;
use usbnet_xhci_replies_model::*;

fuzz_target!(|data: &[u8]| {
    let Some((h, payload)) = data.split_first_chunk::<HEAD>() else { return };
    let a = Answer {
        flags: h[1],
        plen: word(h, 4),
        status: word(h, 8),
        cut: half(h, 12) as u16,
        payload: payload.to_vec(),
    };
    let size = half(h, 2);
    let s = Setup {
        request_type: h[14],
        request: h[15],
        value: half(h, 16) as u16,
        index: half(h, 18) as u16,
    };
    let mut bus = XhciBus { xhci: 0x4011, slot: SLOT };
    let (kind, dci) = (h[0] % 5, h[14]);
    // The bytes an OUT sends, and the bound past which the op refuses them.
    let bound = [0, CONTROL_MAX, 0, BULK_MAX, REPORT_MAX][usize::from(kind)];
    let out_data: Vec<u8> = (0..size % (bound + 9)).map(|i| i as u8 ^ h[1]).collect();
    let refused =
        kind == 1 && out_data.len() > bound || kind > 2 && !(1..=bound).contains(&out_data.len());
    let room = size % (if kind == 0 { CONTROL_MAX } else { NOTIFY_MAX } + 64);
    let (count, word_len) = match kind {
        0 | 2 => (payload.len().saturating_sub(2), 2),
        _ => (out_data.len(), 4),
    };
    let played = a.clone();
    play(move |req| played.to(req, count, word_len));
    forget_calls();
    let mut out = vec![UNTOUCHED; room];
    let got: Result<Option<usize>, i32> = match kind {
        0 => bus.control_in(s, &mut out).map(Some),
        1 => bus.control_out(s, &out_data).map(|()| None),
        2 => bus.interrupt_in_poll(dci, &mut out),
        3 => bus.bulk_out(&out_data).map(Some),
        _ => bus.interrupt_out(dci, &out_data).map(Some),
    };
    let asked = calls();
    if refused {
        assert_eq!((got, asked.len()), (Err(E_INVAL), 0), "refused before it is sent");
        return;
    }
    let [one] = &asked[..] else { panic!("{} calls for one transfer", asked.len()) };
    let req = &one.req;
    let reply = a.to(req, count, word_len);
    let ask = room.min(if kind == 0 { CONTROL_MAX } else { NOTIFY_MAX });
    let len = (out_data.len() as u16).to_le_bytes();
    let (body, cap) = match kind {
        0 => (setup_body(&s, ask), DATA_AT + 2 + CONTROL_MAX),
        1 => {
            ([setup_body(&s, out_data.len()), out_data.clone()].concat(), DATA_AT + 2 + CONTROL_MAX)
        }
        2 => (vec![SLOT, dci, ask as u8, 0], DATA_AT + 2 + NOTIFY_MAX),
        3 => ([&[SLOT, 0, len[0], len[1]][..], &out_data].concat(), DATA_AT + 4),
        _ => ([&[SLOT, dci, len[0], len[1]][..], &out_data].concat(), DATA_AT + 4),
    };
    sent(req, OPS[usize::from(kind)], &body);
    let r = called(req, reply.as_deref(), cap);
    let want = match kind {
        0 => counted(r, 2, ask, true),
        1 => r.map(|_| None),
        2 if r == Err(E_AGAIN) => Ok(None),
        2 => counted(r, 2, ask, true),
        _ => counted(r, 4, out_data.len(), false),
    };
    assert_eq!(got, want, "kind {kind} flags {:#x}", a.flags);
    match (kind, got) {
        (0 | 2, Ok(Some(n))) => {
            let reply = reply.expect("a reply");
            assert_eq!(out[..n], reply[DATA_AT + 2..DATA_AT + 2 + n], "bytes not the reply's");
            assert!(out[n..].iter().all(|&b| b == UNTOUCHED), "bytes past the count written");
        }
        _ => assert!(out.iter().all(|&b| b == UNTOUCHED), "a refused reply was copied"),
    }
});
