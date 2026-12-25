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

//! What a page says when it would not fit in the memory a machine of
//! 256 MB has left, drawn at the largest text size against its golden:
//! how large it is, what it needs, what is free, and what to do. Its own
//! binary, so the scale and the text size race no other test.
//! SETUP_GOLDEN=update refreshes the frame.

#[path = "../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;

use capsule_browser_proofs::browser::doc_paint::paint_doc;
use capsule_browser_proofs::browser::fetch::render_error::render_error;
use capsule_browser_proofs::browser::layout::boxmodel::css_px;
use capsule_browser_proofs::browser::mem_room::{page_refused, room, Stand};
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::font::ttf::text_scale;

use golden::check;
use shot::Shot;

#[test]
fn the_low_memory_page_reads_whole_at_the_largest_text_size() {
    set_scale(4);
    text_scale::set_steps(text_scale::step_count() - 1);
    let mb = 1u64 << 20;
    let r = room(Stand { heap_free: 12 * mb, heap_unmapped: 64 * mb, machine_free: Some(48 * mb) });
    let said = page_refused(4 << 20, r).expect("refused");
    let (w, h) = (1280u32, 800u32);
    let doc = render_error(&said, css_px(w as i32) as u32);
    let mut px = vec![0u32; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    paint_doc(Some(&doc), "", 0, &mut fb);
    let last = doc.lines.last().map(|l| l.y + l.height).unwrap_or(0);
    assert!(last > 0 && (last as u32) < h, "the words fit the window: {last}");
    check("low_memory_page", &Shot { w, h, px });
    text_scale::set_steps(1);
}
