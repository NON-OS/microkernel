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

//! The request decode of the socks5_request target, against the marker
//! bytes the capsule exports to its own tests.

use socks5_proofs::request::{ask, Ask};

// The marker bytes, which the capsule exports only to its own tests.
#[path = "../../../capsule_socks5/src/server/request/marks.rs"]
mod marks;
use marks::{
    STATUS_ASK, STREAM_BYTES, STREAM_NUMBERED, STREAM_NUMBERED_ON, STREAM_RESET, STREAM_RESET_ON,
};

fn word(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

/// The request decode on one frame: what it names is the bytes it was
/// given, and it refuses only what has no known shape.
pub fn request(frame: &[u8]) {
    match ask(frame) {
        Some(Ask::Stream(rest)) => {
            assert_eq!(frame[0], STREAM_BYTES);
            assert_eq!(rest, &frame[1..]);
        }
        Some(Ask::Reset) => assert_eq!(frame[0], STREAM_RESET),
        Some(Ask::Status) => assert_eq!(frame[0], STATUS_ASK),
        Some(Ask::Numbered(seq, rest)) => {
            assert_eq!(frame[0], STREAM_NUMBERED);
            assert_eq!(seq, word(&frame[1..5]));
            assert_eq!(rest, &frame[5..]);
        }
        Some(Ask::ResetOn(stream)) => {
            assert_eq!(frame[0], STREAM_RESET_ON);
            assert_eq!(stream, word(&frame[1..5]));
            assert_ne!(stream, 0, "stream 0 is the unnamed one, never named");
        }
        Some(Ask::NumberedOn(stream, seq, rest)) => {
            assert_eq!(frame[0], STREAM_NUMBERED_ON);
            assert_eq!(stream, word(&frame[1..5]));
            assert_ne!(stream, 0, "stream 0 is the unnamed one, never named");
            assert_eq!(seq, word(&frame[5..9]));
            assert_eq!(rest, &frame[9..]);
        }
        None => assert!(
            frame.is_empty()
                || ![
                    STREAM_BYTES,
                    STREAM_RESET,
                    STREAM_NUMBERED,
                    STREAM_RESET_ON,
                    STREAM_NUMBERED_ON,
                    STATUS_ASK
                ]
                .contains(&frame[0])
                || (frame[0] == STREAM_NUMBERED && frame.len() < 5)
                || (frame[0] == STREAM_RESET_ON && (frame.len() < 5 || frame[1..5] == [0; 4]))
                || (frame[0] == STREAM_NUMBERED_ON && (frame.len() < 9 || frame[1..5] == [0; 4])),
            "a frame of a known shape was refused"
        ),
    }
}
