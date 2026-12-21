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

//! Any bytes as what a client and a CDC-ACM device send the driver, through
//! its own source mounted by cdc_acm_proofs: a request's body is exactly
//! the length its header names, a reply reads back as the status and data
//! it was framed with, a line state is taken only from a notice about this
//! interface, and the receive queue keeps bytes in order up to its bound.

#![no_main]

use cdc_acm_proofs::acm::{serial_state, Rx, State};
use cdc_acm_proofs::frame::{decode, reply};
use cdc_acm_proofs::wire::HDR_LEN;
use libfuzzer_sys::fuzz_target;

/// acm/rx.rs RX_CAP: the most the queue holds for a client.
const RX_CAP: usize = 16 * 1024;

fn request(msg: &[u8]) {
    let Some((req, body)) = decode(msg) else { return };
    let len = u32::from_le_bytes(msg[16..20].try_into().unwrap()) as usize;
    assert_eq!(body, &msg[HDR_LEN..HDR_LEN + len], "the body is the length the header names");
    let mut tx = vec![0u8; HDR_LEN + 4 + body.len() % 300];
    let n = reply(&mut tx, &req, len as i32, body);
    let (back, data) = decode(&tx[..n]).expect("a reply reads back");
    assert_eq!((back.op, back.id), (req.op, req.id));
    assert_eq!(&data[..4], &(len as i32).to_le_bytes());
    assert_eq!(&data[4..], &body[..data.len() - 4]);
}

fn notice(n: &[u8], comm: u8) {
    let Some(s) = serial_state(n, comm) else { return };
    assert!(n[0] == 0xA1 && n[1] == 0x20 && u16::from_le_bytes([n[4], n[5]]) == u16::from(comm));
    assert!(s & !0x7F == 0);
    let mut st = State::default();
    st.seen(s);
    assert_eq!(st.take(), s, "a state read now is the lines and the events");
    assert_eq!(st.take() & !0x3, 0, "events are forgotten once read");
}

fn queue(steps: &[u8]) {
    let (mut rx, mut model) = (Rx::default(), std::collections::VecDeque::new());
    for (i, s) in steps.chunks(2).enumerate() {
        let n = usize::from(s[0]) * 97;
        if s.get(1).is_some_and(|b| b & 1 == 0) {
            assert_eq!(rx.fits(n), model.len() + n <= RX_CAP);
            let bytes: Vec<u8> = (0..n).map(|j| (i + j) as u8).collect();
            rx.put(&bytes);
            let room = RX_CAP - model.len();
            model.extend(bytes.iter().take(room));
        } else {
            let got = rx.take(n);
            let want: Vec<u8> = model.drain(..n.min(model.len())).collect();
            assert_eq!(got, want, "bytes come out in the order they came");
        }
        assert_eq!(rx.queued(), model.len());
        assert!(rx.queued() <= RX_CAP);
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, b)) = data.split_first() else { return };
    match pick % 3 {
        0 => request(b),
        1 => notice(b, pick >> 2),
        _ => queue(b),
    }
});
