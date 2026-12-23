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

//! About answers a press where it draws: at 1x, 1.25x, 1.5x and 2x, in a
//! window and enlarged, every point of an entry of the rail, of a line of the
//! Proofs list and of an action at the foot names that one, and no two share
//! a point. Its own binary, so setting the scale races no other test.

use apps_proofs::about::section::SECTIONS;
use apps_proofs::about::state::State;
use apps_proofs::about::ui::frame as paint;
use apps_proofs::about::ui::hit::{at, Target};
use apps_proofs::about::ui::metrics::{frame, WIN_H, WIN_W};
use apps_proofs::about::ui::nav_geom::rect;
use apps_proofs::about::ui::proofs::lines;
use apps_proofs::about::ui::proofs::sizes::{pane, Sizes};
use apps_proofs::about::ui::status_bar::keys;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::design::scale::{scale, set_scale};

fn painted(w: u32, h: u32) -> State {
    let mut s = State::new();
    s.proofs.tick();
    let mut px = vec![0u32; (w * h) as usize];
    paint(&mut s, &mut PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h });
    s
}

fn corners(x: u32, y: u32, w: u32, h: u32) -> [(i32, i32); 4] {
    let (x0, y0, x1, y1) = (x as i32, y as i32, (x + w - 1) as i32, (y + h - 1) as i32);
    [(x0, y0), (x1, y0), (x0, y1), (x1, y1)]
}

fn every_target_is_hit_where_it_is_drawn(w: u32, h: u32, what: &str) {
    let mut s = painted(w, h);
    let f = frame(w, h);
    for (i, section) in SECTIONS.iter().enumerate() {
        let r = rect(&f, i);
        for (x, y) in corners(r.x, r.y, r.w, r.h) {
            assert_eq!(at(&s, x, y), Some(Target::Nav(*section)), "{what}: entry {i}");
        }
    }
    let shown = keys(&s);
    assert_eq!(shown.len(), 5, "{what}: every action of the board fits");
    for (key, r) in shown {
        for (x, y) in corners(r.x, r.y, r.w, r.h) {
            assert_eq!(at(&s, x, y), Some(Target::Key(key)), "{what}: {key:?}");
        }
    }
    let sizes = Sizes::of(w, h);
    let pane = pane(w, h, &sizes);
    for i in 0..s.proofs.items().len() {
        s.proofs.choose(i);
        s.reveal_line();
        let a = lines::area(&s.proofs, &pane, &sizes);
        let top = a.y + lines::top(&s.proofs, i, &sizes) - s.proofs.scroll;
        assert!(top >= a.y && top + sizes.row_h <= a.y + a.h, "{what}: line {i} is not whole");
        for (x, y) in corners(a.x, top, a.w, sizes.row_h) {
            assert_eq!(at(&s, x, y), Some(Target::Line(i)), "{what}: line {i}");
        }
        assert_eq!(at(&s, a.x as i32, a.y as i32 - 1), None, "{what}: the head is no line");
    }
}

#[test]
fn every_target_is_hit_where_it_is_drawn_at_every_scale() {
    for q in [4, 5, 6, 8] {
        set_scale(q);
        let s = scale();
        for (w, h) in [(WIN_W, WIN_H), (1280, 690), (1920, 1040)] {
            every_target_is_hit_where_it_is_drawn(s.px(w), s.px(h), &format!("q={q} {w}x{h}"));
        }
    }
    set_scale(4);
}
