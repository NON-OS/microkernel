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

//! Any bytes as a request another program sends a Wi-Fi driver, and into a
//! reply buffer of any length: the link protocol of net_core, its refusals
//! and the join request of the settings panel. Nothing panics; a reply names
//! the operation and request it answers and holds the length it says; a frame
//! is sent as it came or not at all; a join request lies inside its input.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_wifi_core::netif::wire::{parse_request, HDR_LEN, MAGIC_NNET, VERSION};
use nonos_wifi_core::netif::{is_link, refuse_link, serve, LinkPort, MAX_RESPONSE};
use nonos_wifi_core::softmac::engine::refuse;
use nonos_wifi_core::softmac::join::parse_connect;

struct Port<'a> {
    up: bool,
    frame: Option<&'a [u8]>,
    sent: Option<Vec<u8>>,
}

impl LinkPort for Port<'_> {
    fn mac(&self) -> Option<[u8; 6]> {
        self.up.then_some([2, 0, 0, 0, 0, 1])
    }
    fn link_up(&self) -> bool {
        self.up
    }
    fn poll_rx(&mut self, out: &mut [u8]) -> Option<usize> {
        let f = self.frame.take()?;
        out.get_mut(..f.len())?.copy_from_slice(f);
        Some(f.len())
    }
    fn send_tx(&mut self, frame: &[u8]) -> bool {
        self.sent = Some(frame.to_vec());
        self.up
    }
}

/// A reply of `n` octets answers `req` and is as long as its header says.
fn answers(req: &[u8], out: &[u8], n: usize) {
    assert_eq!(out[..4], MAGIC_NNET.to_le_bytes());
    if req.len() >= HDR_LEN {
        assert!(out[6..8] == req[6..8] && out[12..16] == req[12..16]);
    }
    let said = u32::from_le_bytes(out[16..20].try_into().unwrap());
    assert_eq!(n, HDR_LEN + said as usize);
}

fuzz_target!(|data: &[u8]| {
    let Some((&[mode, op, room, heard], body)) = data.split_first_chunk::<4>() else { return };
    if let Some(c) = parse_connect(body) {
        let (s, p) = (c.ssid.len(), c.pass.len());
        assert!((1..=32).contains(&s) && c.ssid == &body[1..1 + s]);
        assert_eq!((usize::from(body[1 + s]), c.pass), (p, &body[2 + s..2 + s + p]));
        let flags = body.get(2 + s + p).copied().unwrap_or(0);
        assert_eq!((c.wpa3_only, c.hidden), (flags & 1 != 0, flags & 2 != 0));
    }

    let mut req = body.to_vec();
    if mode & 1 != 0 && req.len() >= HDR_LEN {
        req[..4].copy_from_slice(&MAGIC_NNET.to_le_bytes());
        req[4..6].copy_from_slice(&VERSION.to_le_bytes());
        req[6..8].copy_from_slice(&u16::from(op).to_le_bytes());
        // The payload length is the input's own, or short of the end.
        if mode & 2 != 0 {
            req[17..20].fill(0);
        }
    }
    let parsed = parse_request(&req);
    assert!(parsed.is_none() || is_link(&req));
    let frame = &body[..usize::from(heard).min(body.len())];
    let mut port = Port { up: mode & 4 != 0, frame: Some(frame), sent: None };
    let mut out = vec![0; if mode & 8 != 0 { usize::from(room) } else { MAX_RESPONSE }];
    if let Some(n) = serve(&req, &mut port, &mut out) {
        answers(&req, &out, n);
    }
    if let Some(sent) = port.sent {
        let said = u32::from_le_bytes(req[16..20].try_into().unwrap()) as usize;
        assert_eq!(sent, req[HDR_LEN..HDR_LEN + said]);
    }
    for refusal in [refuse_link, refuse] {
        out.fill(0);
        let n = refusal(&req, &mut out);
        assert_eq!(n == 0, out.len() < HDR_LEN + 4);
        if n != 0 {
            answers(&req, &out, n);
        }
    }
});
