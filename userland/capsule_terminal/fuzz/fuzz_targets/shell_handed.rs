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

//! Any bytes as what the desktop shell hands the terminal and as a policy
//! reply, through the terminal's own readers mounted by path: a line runs
//! only as the keyboard could have typed it, and a policy string is only
//! ever the answer to the field asked.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_policy_proto::{Header, E_OK, HDR_LEN, KIND_STR, OP_GET};

#[path = "../../src/term/handed/parse.rs"]
mod handed;
#[path = "shell_handed/term.rs"]
mod term;
#[path = "../../src/term/identity/wire.rs"]
mod wire;

use handed::Handed;

fn line(body: &[u8]) {
    let Some(h) = handed::parse(body) else { return };
    let (l, word) = match h {
        Handed::Run(l) => (l, handed::RUN),
        Handed::Type(l) => (l, handed::TYPE),
    };
    assert_eq!(&body[4..4 + word.len()], word);
    assert_eq!(&body[4 + word.len()..], l);
    assert!(!l.is_empty() && l.len() <= term::dimensions::LINE_MAX);
    assert!(core::str::from_utf8(l).is_ok());
    assert!(l.iter().all(|&b| b >= 0x20 && b != 0x7f));
    if let Handed::Run(l) = h {
        assert!(l.iter().any(|&b| b != b' '));
    }
}

fn policy(field: u32, rx: &[u8]) {
    let mut req = [0u8; wire::REQ_LEN];
    wire::request(field, &mut req);
    let asked = Header::decode(&req).unwrap();
    assert_eq!(
        (asked.op, asked.field, asked.kind, asked.payload_len),
        (OP_GET, field, KIND_STR, 0)
    );
    let Some(s) = wire::decode_str(field, rx) else { return };
    let h = Header::decode(&rx[..HDR_LEN]).unwrap();
    assert_eq!((h.op, h.field, h.kind, h.status), (OP_GET, field, KIND_STR, E_OK));
    assert_eq!(s, &rx[HDR_LEN..HDR_LEN + h.payload_len as usize]);
}

fuzz_target!(|data: &[u8]| {
    let Some((h, b)) = data.split_first_chunk::<5>() else { return };
    if h[0] & 1 == 0 {
        line(b);
    } else {
        policy(u32::from_le_bytes([h[1], h[2], h[3], h[4]]), b);
    }
});
