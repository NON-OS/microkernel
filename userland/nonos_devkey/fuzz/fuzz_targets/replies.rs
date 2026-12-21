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

//! The replies a Terminal reads from the keyring: any bytes, under any
//! sequence number, are read whole or refused, never a panic; a reply that
//! reads is exactly the layout of what it read as, and a refusal is never a
//! positive status. So a reply to another request, cut short or with bytes
//! past its body, never reads.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_devkey::{answer, key, quoted, withdrawn, Answer, EINPROGRESS};

fn head(seq: u32, status: i32) -> Vec<u8> {
    [seq.to_le_bytes(), status.to_le_bytes()].concat()
}

fn sized(seq: u32, body: &[u8]) -> Vec<u8> {
    [head(seq, 0), (body.len() as u32).to_le_bytes().to_vec(), body.to_vec()].concat()
}

fuzz_target!(|data: &[u8]| {
    let Some((seq, reply)) = data.split_first_chunk::<4>() else { return };
    let seq = u32::from_le_bytes(*seq);
    match answer(reply, seq) {
        Ok(Answer::Pending(t)) => {
            assert_eq!(reply, [head(seq, EINPROGRESS), t.to_le_bytes().to_vec()].concat())
        }
        Ok(Answer::Sealed(index)) => assert_eq!(reply, sized(seq, &index)),
        Err(s) => assert!(s < 0),
    }
    match key(reply, seq) {
        Ok(k) => assert_eq!(reply, [head(seq, 0), k.to_vec()].concat()),
        Err(s) => assert!(s < 0),
    }
    match quoted(reply, seq) {
        Ok(r) => assert_eq!(reply, sized(seq, &r)),
        Err(s) => assert!(s < 0),
    }
    match withdrawn(reply, seq) {
        Ok(()) => assert_eq!(reply, head(seq, 0)),
        Err(s) => assert!(s < 0),
    }
});
