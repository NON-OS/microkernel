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

//! Any bytes as the stream a Roughtime server answers on and as the message
//! inside it (userland/roughtime): the framing, the message reader and the
//! checks of an answer never panic, a packet taken lies inside the bytes,
//! and no answer is believed under a key whose secret nobody here holds.

#![no_main]

use libfuzzer_sys::fuzz_target;
use net_proofs::roughtime::message::Message;
use net_proofs::roughtime::packet::unframe;
use net_proofs::roughtime::request::build;
use net_proofs::roughtime::tag::{CERT, NONC, PATH, SREP, TYPE};
use net_proofs::roughtime::verify::verify;

const NONCE: [u8; 32] = [0x5a; 32];
const KEY: [u8; 32] = [0x3b; 32];

fuzz_target!(|data: &[u8]| {
    if let Ok(Some((message, used))) = unframe(data) {
        assert!(used <= data.len() && message.len() + 12 == used);
    }
    if let Ok(m) = Message::parse(data) {
        for tag in [NONC, TYPE, PATH, SREP, CERT] {
            let _ = m.get(tag);
        }
    }
    let request = build(&NONCE, &KEY);
    assert!(verify(data, &request, &NONCE, &KEY).is_err());
});
