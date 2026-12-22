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

//! A popup any client asks for, decoded as OP_POPUP_OPEN decodes its body,
//! opened over a parent window anywhere on an output of any size: the popup
//! the manager draws lies on the output below the menubar's foot, has a
//! width and a height, and its place on the parent is where it is drawn, held to an i32.

#![no_main]

use libfuzzer_sys::fuzz_target;
use wm_proofs::geometry::Rect;
use wm_proofs::window::popup::{self, POPUP_OPEN_REQ_LEN};
use wm_proofs::window::{Kind, Visibility, Window};

fn word(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes(b[i * 4..i * 4 + 4].try_into().unwrap())
}

fuzz_target!(|data: &[u8]| {
    let Some((at, body)) = data.split_first_chunk::<28>() else { return };
    let Some(ask) = popup::decode(body) else { return };
    assert_eq!(body.len(), POPUP_OPEN_REQ_LEN, "only a whole body decodes");
    let rect = Rect { x: word(at, 0), y: word(at, 1), width: word(at, 2), height: word(at, 3) };
    let parent = Window {
        owner_pid: 7,
        window_id: ask.parent_id,
        rect,
        kind: Kind::Normal,
        visibility: Visibility::Visible,
        z: 1,
        in_use: true,
        full_screen: false,
        parent: 0,
        grab: false,
    };
    let (dw, dh, top) = (word(at, 4), word(at, 5), word(at, 6));
    let (win, placed) = popup::open(&ask, &parent, 2, (dw, dh), top);
    let r = placed.rect;
    let top = top.min(dh);
    let (x_hi, y_hi) = (u64::from(dw.max(1)), u64::from(top) + u64::from((dh - top).max(1)));
    assert!(r.width >= 1 && r.height >= 1, "a popup has a size");
    assert!(u64::from(r.x) + u64::from(r.width) <= x_hi, "a popup ends on the output");
    assert!(r.y >= top, "a popup starts below the menubar's foot");
    assert!(u64::from(r.y) + u64::from(r.height) <= y_hi, "a popup ends on the output");
    let rel = |at: u32, from: u32| {
        (i64::from(at) - i64::from(from)).clamp(i32::MIN.into(), i32::MAX.into())
    };
    assert_eq!(rel(r.x, rect.x), i64::from(placed.rel_x), "rel x, held to an i32");
    assert_eq!(rel(r.y, rect.y), i64::from(placed.rel_y), "rel y, held to an i32");
    assert!(win.rect == r && win.window_id == ask.window_id && win.parent == ask.parent_id);
    assert!(win.kind == Kind::Popup && win.owner_pid == parent.owner_pid);
});
