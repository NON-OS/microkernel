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

//! Any bytes as the connect and link replies a Wi-Fi driver sends the
//! client, and as the network and passphrase a join is sent with. Nothing
//! panics; each reply reads every field from its own offset and as zero,
//! or as lost, past the reply's end; a link's SSID is never longer than
//! the reply or SSID_MAX, and it pins WPA3 only while associated. A join
//! body holds the SSID, the passphrase and the flags at their places.

#![no_main]

#[path = "../../src/join_wire/mod.rs"]
mod join_wire;
#[path = "../../src/network.rs"]
mod network;

use join_wire::{encode_join, parse_connect_reply, parse_link, JoinFlags, LinkEnded};
use join_wire::{JOIN_BODY_MAX, JOIN_PASS_MAX};
use libfuzzer_sys::fuzz_target;
use network::SSID_MAX;

fn le32(b: &[u8], at: usize) -> u32 {
    b.get(at..at + 4).map_or(0, |w| u32::from_le_bytes(w.try_into().unwrap()))
}

fuzz_target!(|data: &[u8]| {
    let Some((&[split, flags], body)) = data.split_first_chunk::<2>() else { return };

    let c = parse_connect_reply(body);
    assert_eq!(c.is_none(), body.len() < 4);
    if let Some(c) = c {
        assert_eq!(c.code, le32(body, 0) as i32);
        let whole = body.len() >= 33;
        let counts = [c.sent, c.recv, c.data, c.eapol, c.probe, c.deauth, c.to_us];
        for (i, n) in counts.into_iter().enumerate() {
            assert_eq!(n, if whole { le32(body, 4 + 4 * i) } else { 0 });
        }
        let at = |i: usize| if whole { body.get(i).copied().unwrap_or(0) } else { 0 };
        assert_eq!((c.state, c.akm), (at(32), at(33)));
        let ap =
            if whole && body.len() >= 36 { u16::from_le_bytes([body[34], body[35]]) } else { 0 };
        assert_eq!(c.ap_code, ap);
    }

    let l = parse_link(body);
    assert_eq!(l.is_none(), body.len() < 8);
    if let Some(l) = l {
        let len = usize::from(body[7]).min(SSID_MAX).min(body.len() - 8);
        assert_eq!((l.associated, l.ssid()), (body[0] != 0, &body[8..8 + len]));
        let tail = body.get(9 + len..15 + len).filter(|_| len == usize::from(body[7]));
        match tail {
            Some(t) => {
                let ended = match t[0] {
                    0 => LinkEnded::No,
                    2 => LinkEnded::Left,
                    _ => LinkEnded::Lost,
                };
                assert_eq!(l.ended, ended);
                assert_eq!(l.last_join.map(|j| j.seq), (t[1] != 0).then_some(t[1]));
                assert_eq!(l.transition_disable, body.get(15 + len).copied().unwrap_or(0));
            }
            None => {
                assert_eq!((l.ended, l.last_join, l.transition_disable), (LinkEnded::Lost, None, 0))
            }
        }
        if len < usize::from(body[7]) {
            assert_eq!(l.akm, 0, "an AKM read past a cut SSID");
        }
        assert!(!l.pins_wpa3() || l.associated);
        assert!(!l.joined_with_sae(l.ssid()) || l.pins_wpa3_on(l.ssid()));
    }

    let (ssid, pass) = body.split_at(usize::from(split).min(body.len()));
    let flags = JoinFlags { wpa3_only: flags & 1 != 0, hidden: flags & 2 != 0 };
    let mut out = [0xa5u8; JOIN_BODY_MAX];
    let n = encode_join(ssid, pass, flags, &mut out);
    let (sl, pl) = (ssid.len().min(SSID_MAX), pass.len().min(JOIN_PASS_MAX));
    assert_eq!(n, 3 + sl + pl);
    assert_eq!((usize::from(out[0]), &out[1..1 + sl]), (sl, &ssid[..sl]));
    assert_eq!((usize::from(out[1 + sl]), &out[2 + sl..2 + sl + pl]), (pl, &pass[..pl]));
    assert_eq!(out[2 + sl + pl], u8::from(flags.wpa3_only) | u8::from(flags.hidden) << 1);
});
