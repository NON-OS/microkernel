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

//! What every decoder holds (any_request.rs) over hostile bodies: each
//! decoder near its length, from a good body or noise, so the decoders the
//! sweep does not model (a present, a layer's content, their
//! parts blocks, the cursor shape and two toggles) are met here too.

use super::hostile::body;
use super::rng::Rng;
use crate::any_request::{hold, DECODERS};
use crate::protocol::*;

/// A parts block: two boxes inside a 64 by 64 box at (8, 8).
const PARTS: [u32; 17] = [2, 8, 8, 4, 4, 40, 40, 32, 32, 0, 0, 0, 0, 0, 0, 0, 0];

fn good(op: u8) -> (usize, Vec<u32>) {
    let present = [1, 0, 2, 3, 8, 8, 64, 64];
    let content = [7, 0, 9, 1, 3, 4, 1, 8, 8, 64, 64, 0, 0, 640, 480, 0];
    let with = |head: &[u32], tail: &[u32]| [head, tail].concat();
    match op {
        0 => (DAMAGE_COMMIT_REQ_LEN, vec![]),
        1 => (SCREENSHOT_REQ_LEN, vec![]),
        2 => (ACCESSIBILITY_GET_REQ_LEN, vec![]),
        3 => (LAYER_CONTENT_REQ_LEN, content.to_vec()),
        4 => (SCENE_SUBMIT_REQ_LEN, vec![]),
        5 => (SCENE_SUBMIT_LAYER_REQ_LEN, vec![]),
        6 => (SCENE_REMOVE_LAYER_REQ_LEN, vec![]),
        7 => (FOCUS_SET_WINDOW_REQ_LEN, vec![]),
        8 => (FOCUS_SET_REQ_LEN, vec![]),
        9 => (CURSOR_UPDATE_V3_LEN, vec![]),
        10 => (CURSOR_SHAPE_REQ_LEN, vec![5, 0, 1, 0]),
        11 => (PRESENT_REQ_LEN, present.to_vec()),
        12 => (PRESENT_LAYER_REQ_LEN, with(&present, &[2, 0])),
        13 => (SCENE_REMOVE_REQ_LEN, vec![]),
        14 => (LID_REQ_LEN, vec![]),
        15 => (IDLE_BLANK_REQ_LEN, vec![1]),
        16 => (FRAME_TRACE_REQ_LEN, vec![1]),
        17 => (BRIGHTNESS_STEP_REQ_LEN, vec![]),
        18 => (OUTPUT_LAYOUT_REQ_LEN, vec![]),
        19 => (INDICATOR_REQ_LEN, vec![]),
        20 => (NIGHT_LIGHT_REQ_LEN, vec![]),
        21 => (OUTPUT_SCALE_REQ_LEN, vec![]),
        22 => (SET_VCP_REQ_LEN, vec![]),
        23 | 24 => (LAYER_CONTENT_PARTS_REQ_LEN, with(&content, &PARTS)),
        _ => (PRESENT_LAYER_PARTS_REQ_LEN, with(&with(&present, &[2, 0]), &PARTS)),
    }
}

#[test]
fn every_decoder_holds_the_fuzz_property_for_hostile_bodies() {
    for op in 0..DECODERS {
        let (len, ok) = good(op);
        let mut r = Rng::new(0x4655_5A5A_0000 + u64::from(op));
        let took = (0..20_000).filter(|_| hold(op, &body(&mut r, len, &ok))).count();
        if !ok.is_empty() {
            assert!(took >= 1_000, "decoder {op} took {took} of 20000");
        }
    }
}

#[test]
fn a_parts_block_out_of_its_box_or_past_its_count_is_refused() {
    let present = [1, 0, 2, 3, 8, 8, 64, 64, 2, 0];
    let bytes = |w: &[u32]| w.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>();
    let at = |i: usize, v: u32| {
        let mut p = PARTS;
        p[i] = v;
        bytes(&[&present[..], &p[..]].concat())
    };
    assert!(hold(25, &at(0, 2)), "the good block");
    assert!(!hold(25, &at(5, 41)), "a box past the right edge");
    assert!(!hold(25, &at(2, 7)), "a box above the top");
    assert!(!hold(25, &at(9, 1)), "a word past the count");
    assert!(!hold(25, &at(0, 0)) && !hold(25, &at(0, 5)), "a count of 0 or over MAX_PARTS");
}

#[test]
fn a_parts_count_of_none_or_past_max_parts_is_refused_whatever_the_boxes() {
    let present = [1, 0, 2, 3, 8, 8, 64, 64, 2, 0];
    let bytes = |w: &[u32]| w.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>();
    let block = |count: u32, boxes: [u32; 16]| {
        let mut b = present.to_vec();
        b.push(count);
        b.extend(boxes);
        bytes(&b)
    };
    let four = [8, 8, 4, 4, 20, 8, 4, 4, 8, 20, 4, 4, 20, 20, 4, 4];
    assert!(hold(25, &block(MAX_PARTS as u32, four)), "four boxes, all named");
    assert!(!hold(25, &block(MAX_PARTS as u32 + 1, four)), "a count past MAX_PARTS");
    assert!(!hold(25, &block(0, [0; 16])), "a count of none, every word zero");
}
