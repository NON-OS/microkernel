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

//! Any bytes as what a monitor answers the display driver with over DDC/CI,
//! read by the driver as it ships (`ddc/caps.rs`, `caps_list.rs`,
//! `caps_walk.rs`, `caps_frame.rs`, `reply.rs`): a capabilities string
//! taken reads back the same once written as a vcp list, and a code with
//! values is a code listed; a capabilities reply gives only the string its
//! framing holds; and a VCP reply gives only the values of a whole,
//! checked reply to the control asked.

#![no_main]

use intel_display_proofs::ddc::caps::{Caps, VALUES_MAX};
use intel_display_proofs::ddc::caps_frame::{fragment, CAPS_READ, CAPS_REPLY, FRAGMENT_MAX};
use intel_display_proofs::ddc::frame::{xor, DISPLAY, GET_VCP_REPLY, REPLY_SEED};
use intel_display_proofs::ddc::reply::{parse, REPLY_LEN};
use intel_display_proofs::ddc::vcp::{INPUT_SOURCE, POWER_MODE};
use libfuzzer_sys::fuzz_target;

/// `c` written back as a vcp list, codes in order, each value list after
/// its code.
fn written(c: &Caps) -> Vec<u8> {
    let mut s = b"(prot(monitor)vcp(".to_vec();
    for code in (0..=255u8).filter(|&k| c.has(k)) {
        s.extend(format!("{code:02X}").bytes());
        let values = c.listed(code);
        if !values.is_empty() {
            s.push(b'(');
            s.extend(values.iter().flat_map(|v| format!("{v:02x} ").into_bytes()));
            s.push(b')');
        }
        s.push(b' ');
    }
    s.extend(b"))");
    s
}

fn caps(s: &[u8]) {
    let Some(c) = Caps::parse(s) else { return };
    for code in [INPUT_SOURCE, POWER_MODE] {
        let values = c.listed(code);
        assert!(values.len() <= VALUES_MAX);
        assert!(values.is_empty() || c.has(code), "values of {code:#x}, a code not listed");
        assert!(values.iter().all(|&v| c.lists(code, u16::from(v))));
    }
    assert_eq!(Caps::parse(&written(&c)), Some(c), "written back, read back");
}

fn frames(code: u8, offset: u16, b: &[u8]) {
    let mut r = [0u8; CAPS_READ];
    r[..b.len().min(CAPS_READ)].copy_from_slice(&b[..b.len().min(CAPS_READ)]);
    if let Ok(f) = fragment(offset, &r) {
        let n = usize::from(r[1] & 0x7f);
        assert!(f.len() <= FRAGMENT_MAX && f.len() + 3 == n);
        assert!(r[0] == DISPLAY && r[2] == CAPS_REPLY && xor(REPLY_SEED, &r[..3 + n]) == 0);
        assert_eq!(u16::from_be_bytes([r[3], r[4]]), offset);
        assert_eq!(f, &r[5..2 + n]);
    }
    let mut v = [0u8; REPLY_LEN];
    v[..b.len().min(REPLY_LEN)].copy_from_slice(&b[..b.len().min(REPLY_LEN)]);
    if let Ok(got) = parse(code, &v) {
        assert!(v[0] == DISPLAY && v[1] == 0x88 && xor(REPLY_SEED, &v) == 0);
        assert!(v[2] == GET_VCP_REPLY && v[3] == 0 && v[4] == code);
        assert_eq!(got.max, u16::from_be_bytes([v[6], v[7]]));
        assert_eq!(got.present, u16::from_be_bytes([v[8], v[9]]));
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((head, rest)) = data.split_first_chunk::<3>() else { return };
    caps(rest);
    frames(head[0], u16::from_be_bytes([head[1], head[2]]), rest);
});
