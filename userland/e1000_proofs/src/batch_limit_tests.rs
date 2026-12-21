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

//! Where a batch stops: at its frame limit, leaving the rest for the next
//! one; at its byte limit, so a ring of full-size frames never makes a body
//! net.core refuses; and after one turn of the ring when every slot holds an
//! error.

use crate::batch_ring::{body_frames, Ring};
use crate::constants::queue::RX_DESC_COUNT;
use crate::constants::MAX_ETHERNET_FRAME;
use crate::protocol::{BATCH_MAX_BYTES, BATCH_MAX_FRAMES};

#[test]
fn a_batch_stops_at_its_frame_limit_and_the_rest_wait() {
    let mut r = Ring::new();
    for i in 0..5 {
        r.complete(i, &[i as u8; 64]);
    }
    let mut gave = Vec::new();
    assert_eq!(body_frames(&r.take(3, &mut gave).unwrap()).unwrap().len(), 3);
    assert_eq!(body_frames(&r.take(3, &mut gave).unwrap()).unwrap().len(), 2);
    assert_eq!(gave, [0, 1, 2, 3, 4]);
}

#[test]
fn a_ring_of_errors_is_looked_at_once_and_gives_no_batch() {
    let mut r = Ring::new();
    for i in 0..RX_DESC_COUNT as u16 {
        r.fail(i);
    }
    let mut gave = Vec::new();
    assert_eq!(r.take(24, &mut gave), None);
    assert_eq!(gave.len(), RX_DESC_COUNT);
}

#[test]
fn a_ring_of_full_frames_comes_in_batches_inside_the_byte_limit() {
    let mut r = Ring::new();
    for i in 0..RX_DESC_COUNT as u16 {
        r.complete(i, &[i as u8; MAX_ETHERNET_FRAME]);
    }
    let per = ((BATCH_MAX_BYTES - 4) / (4 + MAX_ETHERNET_FRAME)).min(BATCH_MAX_FRAMES);
    let (mut gave, mut seen) = (Vec::new(), 0usize);
    while let Some(body) = r.take(BATCH_MAX_FRAMES, &mut gave) {
        assert!(body.len() <= BATCH_MAX_BYTES, "a body of {} bytes", body.len());
        let frames = body_frames(&body).unwrap();
        let left = RX_DESC_COUNT - seen;
        assert_eq!(frames.len(), per.min(left), "every batch but the last is full");
        for f in &frames {
            assert_eq!(f, &vec![seen as u8; MAX_ETHERNET_FRAME], "frame {seen} in order");
            seen += 1;
        }
    }
    assert_eq!(seen, RX_DESC_COUNT);
    assert_eq!(gave, (0..RX_DESC_COUNT as u16).collect::<Vec<_>>());
}
