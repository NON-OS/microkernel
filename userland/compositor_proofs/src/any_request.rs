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

//! What every request decoder of the compositor holds for any bytes a
//! client sends: none panics; one that reads a fixed size takes a body only
//! at that size; and a parts block it takes names 1 to MAX_PARTS boxes, each
//! not empty and wholly inside the box of its request. The host test
//! tests/requests/any_request_tests.rs runs it over hostile bodies.

use crate::protocol::MAX_PARTS;
use crate::requests::area::Area;
use crate::requests::parts::Parts;
use crate::requests::{area, capture, content, place, place_keyed, pointer, present};
use crate::requests::{remove, toggles, vcp};

/// The decoders, by the first byte of `data`, over the rest of it.
pub const DECODERS: u8 = 27;

/// Runs decoder `op % DECODERS` over `body`, checks what it took, and says
/// whether it took the body.
pub fn hold(op: u8, body: &[u8]) -> bool {
    let parts = |p: Parts, bound: Area| {
        let n = p.iter().count();
        assert!((1..=MAX_PARTS).contains(&n), "1 to MAX_PARTS boxes");
        for a in p.iter() {
            assert!(a.width != 0 && a.height != 0, "a part is not empty");
            assert!(a.x >= bound.x && a.y >= bound.y, "a part starts in its box");
            let end = |at: u32, len: u32| u64::from(at) + u64::from(len);
            assert!(end(a.x, a.width) <= end(bound.x, bound.width), "and ends in it");
            assert!(end(a.y, a.height) <= end(bound.y, bound.height), "both ways");
        }
    };
    match op % DECODERS {
        0 => sized(body, area::damage_commit).is_some(),
        1 => sized(body, capture::screenshot).is_some(),
        2 => sized(body, capture::accessibility_get).is_some(),
        3 => sized(body, content::layer_content).is_some(),
        4 => sized(body, place::scene_submit).is_some(),
        5 => sized(body, place_keyed::scene_submit_layer).is_some(),
        6 => sized(body, place_keyed::scene_remove_layer).is_some(),
        7 => sized(body, place_keyed::focus_set_window).is_some(),
        8 => sized(body, pointer::focus_set).is_some(),
        9 => pointer::cursor_update(body).is_some(),
        10 => sized(body, pointer::cursor_shape).is_some(),
        11 => sized(body, present::present).is_some(),
        12 => sized(body, present::present_layer).is_some(),
        13 => sized(body, remove::scene_remove).is_some(),
        14 => sized(body, toggles::lid).is_some(),
        15 => sized(body, toggles::idle_blank).is_some(),
        16 => sized(body, toggles::frame_trace).is_some(),
        17 => sized(body, toggles::brightness_step).is_some(),
        18 => sized(body, toggles::output_layout).is_some(),
        19 => sized(body, toggles::indicator).is_some(),
        20 => sized(body, toggles::night_light).is_some(),
        21 => sized(body, toggles::output_scale).is_some(),
        22 => sized(body, vcp::set_vcp).is_some(),
        23 | 24 => {
            let took = sized(body, content::layer_content_parts);
            took.map(|(set, p)| parts(p, set.area)).is_some()
        }
        _ => {
            let took = sized(body, present::present_layer_parts);
            took.map(|(shown, _, p)| parts(p, shown.area)).is_some()
        }
    }
}

/// `f` over `body`; when it takes the body, it refuses one byte less and
/// one byte more.
fn sized<T>(body: &[u8], f: fn(&[u8]) -> Option<T>) -> Option<T> {
    let took = f(body)?;
    assert!(body.is_empty() || f(&body[..body.len() - 1]).is_none(), "one short");
    let long: Vec<u8> = body.iter().copied().chain([0]).collect();
    assert!(f(&long).is_none(), "one long");
    Some(took)
}
