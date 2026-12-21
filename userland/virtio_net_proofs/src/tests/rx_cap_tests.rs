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

//! The two limits a batch is cut by, each where it bites: frames small
//! enough that the count, not the bytes, ends a batch; and a request
//! header under any other tag or version, which is no request at all.

use super::drive::driver;
use super::harness::Dev;
use super::rx_batch_tests::frames;
use crate::constants::VIRTIO_NET_HDR_LEN;
use crate::protocol::{decode_request, encode_response_header, Request, BATCH_MAX_FRAMES, HDR_LEN};
use crate::server::handlers::rx_fill::fill;

#[test]
fn small_frames_end_a_batch_at_its_frame_count() {
    let (rx, tx) = (Dev::rx(), Dev::tx());
    let mut d = driver(&rx, &tx);
    let waiting = BATCH_MAX_FRAMES as u16 + 6;
    for n in 0..waiting {
        rx.complete(n, u32::from(n), (VIRTIO_NET_HDR_LEN + 60) as u32);
    }
    let first = frames(&fill(&mut d.rx).expect("frames were waiting"));
    assert_eq!(first.len(), BATCH_MAX_FRAMES);
    assert_eq!(frames(&fill(&mut d.rx).expect("the rest")).len(), 6);
}

#[test]
fn another_tag_or_version_is_no_request() {
    let mut h = [0u8; HDR_LEN];
    encode_response_header(&mut h, &Request { op: 1, flags: 0, request_id: 7, payload_len: 0 }, 0);
    assert!(decode_request(&h).is_some());
    for (at, flip) in [(0, 1u8), (3, 0x80), (4, 1), (5, 1)] {
        let mut bad = h;
        bad[at] ^= flip;
        assert!(decode_request(&bad).is_none(), "octet {at}");
    }
}
