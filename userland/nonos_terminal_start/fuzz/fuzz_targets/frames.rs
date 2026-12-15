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
//! The frames between the Marketplace window and the Terminal: a request,
//! a START_RELEASE, and each answer. Any bytes are read whole or refused;
//! a frame that reads is exactly what its writer makes of what was read,
//! and an answer is never read as the answer to another request.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_terminal_start::{
    enrol, parse_reply, parse_request, parse_start_release, refused, request, start_release, Reply,
    OP_STARTED,
};

fuzz_target!(|data: &[u8]| {
    if let Some((seq, name)) = parse_request(data) {
        assert_eq!(request(seq, name).as_deref(), Some(data));
    }
    if let Some((seq, name)) = parse_start_release(data) {
        assert_eq!(start_release(seq, name).as_deref(), Some(data));
    }
    let Some(seq) = data.get(..4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]])) else {
        return;
    };
    assert!(parse_reply(data, seq.wrapping_add(1)).is_none(), "another request");
    let written = match parse_reply(data, seq) {
        None => return,
        Some(Reply::Started(status)) => {
            let mut out = data[..4].to_vec();
            out.extend_from_slice(&OP_STARTED.to_le_bytes());
            out.extend_from_slice(&[0, 0]);
            out.extend_from_slice(&status.to_le_bytes());
            out
        }
        Some(Reply::Enrol(e)) => enrol(seq, &e),
        Some(Reply::Refused(text)) => {
            let Ok(text) = core::str::from_utf8(text) else { panic!("a refusal not UTF-8") };
            refused(seq, text)
        }
    };
    assert_eq!(written, data);
});
