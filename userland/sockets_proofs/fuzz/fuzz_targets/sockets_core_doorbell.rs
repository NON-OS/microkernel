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
//! Any bytes arriving from net.core's pid, taken as its doorbell by
//! net.sockets' own intake: it never panics, and every doorbell it then
//! rings in a client thread reads back as one, goes only to the waiter a
//! client named, and carries only that client's tokens and defined bits.

#![no_main]

use std::sync::Once;

use libfuzzer_sys::fuzz_target;
use nonos_libc::{set_group, set_responder, set_service, take_sent};
use sockets_proofs::sockets::{Kind, SOCKETS};
use sockets_proofs::state;
use sockets_proofs::watch::doorbell_read::{decode_header, entry};
use sockets_proofs::watch::serve;

const CORE: u32 = 40;
const APP: u32 = 500;
const WAITER: u32 = 501;
const TOKENS: [u64; 4] = [11, 22, 33, 44];

static SETUP: Once = Once::new();

fn setup() {
    set_service(b"net.tcp", 4476, CORE);
    set_service(b"net.udp", 4472, CORE);
    set_service(b"net.dns", 4490, 41);
    assert!(state::discover());
    set_group(APP, APP);
    set_group(WAITER, APP);
    // net.core: every WATCH answers level 0, every ARM an empty doorbell.
    set_responder(|_ep, req| {
        let op = u16::from_le_bytes([req[6], req[7]]);
        let payload: Vec<u8> = match op {
            11 => vec![0],
            13 => {
                let mut d = vec![0u8; 22];
                d[0..4].copy_from_slice(b"NRDY");
                d[4..6].copy_from_slice(&1u16.to_le_bytes());
                d
            }
            _ => vec![],
        };
        let mut r = vec![0u8; 20 + payload.len()];
        r[0..4].copy_from_slice(&req[0..4]);
        r[4..6].copy_from_slice(&1u16.to_le_bytes());
        r[6..8].copy_from_slice(&op.to_le_bytes());
        r[16..20].copy_from_slice(&(payload.len() as u32).to_le_bytes());
        r[20..].copy_from_slice(&payload);
        r
    });
    for (i, token) in TOKENS.iter().enumerate() {
        let key = SOCKETS.open(APP, Kind::Stream).unwrap();
        SOCKETS.with(key, |s| s.transport_handle = 7 + i as u32).unwrap();
        let mut b = vec![0u8; 20];
        b[0..4].copy_from_slice(&key.handle.to_le_bytes());
        b[4] = 3;
        b[8..16].copy_from_slice(&token.to_le_bytes());
        b[16..20].copy_from_slice(&WAITER.to_le_bytes());
        serve::watch(APP, &b).unwrap();
    }
}

fuzz_target!(|data: &[u8]| {
    SETUP.call_once(setup);
    let _ = serve::from_core(CORE, data);
    for sent in take_sent() {
        assert_eq!(sent.pid, WAITER, "rung a thread no client named");
        let h = decode_header(&sent.bytes).expect("a doorbell a client accepts");
        for i in 0..h.count {
            let e = entry(&sent.bytes, &h, i).expect("defined bits only");
            assert!(TOKENS.contains(&e.token), "a token no client gave");
        }
    }
    // The waiter takes what it was sent, so the next input starts clear.
    let mut out = [0u8; 4096];
    let _ = serve::arm(WAITER, &0u64.to_le_bytes(), &mut out);
});
