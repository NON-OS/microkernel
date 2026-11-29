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

//! A launch request is one label; its reply reads back and refuses the malformed.

use super::*;

#[test]
fn a_launch_request_is_one_label() {
    assert_eq!(read_launch_request(b"Calculator"), Ok(&b"Calculator"[..]));
    assert_eq!(read_launch_request(b"Image Viewer"), Ok(&b"Image Viewer"[..]));
    assert_eq!(read_launch_request(b""), Err(WireError::Label));
    assert_eq!(read_launch_request(b"calc\0"), Err(WireError::Label));
    assert_eq!(read_launch_request(&[b'a'; LABEL_MAX + 1]), Err(WireError::Label));
}

#[test]
fn a_launch_reply_reads_back_for_every_status() {
    for s in [Status::Opened, Status::Raised, Status::AwaitingConsent, Status::Refused] {
        let mut out = [0u8; LAUNCH_REPLY_MAX];
        let n =
            write_launch_reply(&mut out, s, b"Calculator did not open: busy, try again").unwrap();
        assert_eq!(
            read_launch_reply(&out[..n]),
            Ok((s, &b"Calculator did not open: busy, try again"[..]))
        );
    }
}

#[test]
fn a_malformed_launch_reply_is_refused() {
    let mut out = [0u8; LAUNCH_REPLY_MAX];
    let n = write_launch_reply(&mut out, Status::Opened, b"Calculator is opening").unwrap();
    let b = &out[..n];
    for cut in 0..n {
        assert!(read_launch_reply(&b[..cut]).is_err(), "cut at {cut}");
    }
    let mut long = b.to_vec();
    long.push(b'x');
    assert_eq!(read_launch_reply(&long), Err(WireError::Trailing));
    for s in [0u8, 5, 0xFF] {
        let mut x = b.to_vec();
        x[0] = s;
        assert_eq!(read_launch_reply(&x), Err(WireError::Status), "status {s}");
    }
    assert_eq!(read_launch_reply(&[1, 0]), Err(WireError::Words), "no words");
    assert_eq!(read_launch_reply(&[4, 1, 0x1B]), Err(WireError::Words), "a control byte");
    assert_eq!(write_launch_reply(&mut out, Status::Refused, b""), Err(WireError::Words));
    assert_eq!(
        write_launch_reply(&mut [0u8; 4], Status::Refused, b"too long"),
        Err(WireError::Room)
    );
}
