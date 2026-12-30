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

//! Two windows side by side, as Super+Left and Super+Right leave them: the
//! Terminal on the right half of the work area and About on the left, each
//! framed as the runner frames it at the rect snap_rule gives it, under the
//! shell's chrome, at 1920x1080 and at 3840x2160. Each frame, the shadow
//! aside, stands one gap from the edges of the work area and from the other,
//! and no chrome is drawn over either. A plain field stands in for the
//! wallpaper, so the picture holds the windows and not a photograph.
//! SETUP_GOLDEN=update writes the pictures again.

use demo_screen_proofs::about::About;
use demo_screen_proofs::desk;
use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for, work_area};
use nonos_app_skeleton::runner::snap_rule::halves::{at, GAP, SHADOW};
use nonos_app_skeleton::runner::snap_rule::{half, Rect, Side};
use nonos_app_skeleton::{App, PaintBuffer};
use nonos_libc::show;
use nonos_toolkit::decorations::{content_rect_at, draw_frame_at, DecorationHit, FrameState};

use super::golden::check;
use super::modes::DRIVERS;
use super::shot::Shot;

/// The wallpaper's place, one colour.
const FIELD: u32 = 0xFF1C_2430;

/// `app` framed and painted at the size of `rect`, focused or not.
fn framed<A: App>(app: &mut A, rect: Rect, focused: bool, q: u32) -> Vec<u32> {
    let (_, _, w, h) = rect;
    let mut px = vec![0u32; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    let title = app.manifest().title;
    let state = FrameState { hover: DecorationHit::None, focused };
    draw_frame_at(&mut fb, false, title, state, 0, q);
    let c = content_rect_at(w, h, false, q);
    app.paint(&mut fb.sub(c.x, c.y, c.w, c.h));
    px
}

/// `src` over `dst` by its alpha.
fn over(dst: u32, src: u32) -> u32 {
    let a = src >> 24;
    let mix = |s: u32, d: u32| (s * a + d * (255 - a)) / 255;
    let ch = |v: u32, sh: u32| (v >> sh) & 0xFF;
    let (r, g, b) =
        (mix(ch(src, 16), ch(dst, 16)), mix(ch(src, 8), ch(dst, 8)), mix(ch(src, 0), ch(dst, 0)));
    0xFF00_0000 | r << 16 | g << 8 | b
}

fn halves(w: u32, h: u32) -> Shot {
    learn_display(w, h);
    let q = quarters_for(w, h);
    let work = work_area(w, h, super::frame::foot_band());
    let (left, right) = (half(Side::Left, work, q), half(Side::Right, work, q));
    let (g, m) = (at(GAP, q), at(SHADOW, q));
    assert_eq!(left.0 + m - work.0, g, "{w}x{h}: the gap at the left edge");
    assert_eq!(right.0 + m - (left.0 + left.2 - m), g, "{w}x{h}: the gap between");
    assert_eq!(work.0 + work.2 - (right.0 + right.2 - m), g, "{w}x{h}: the gap at the right");
    assert_eq!(left.1 + m - work.1, g, "{w}x{h}: the gap under the menubar");
    assert_eq!((left.1, left.3), (right.1, right.3), "{w}x{h}: one height");
    assert_eq!(
        left.1 + left.3 - m + g,
        super::frame::foot_top(w, h),
        "{w}x{h}: the gap at the foot"
    );
    // The Terminal's window is open, so the desk under them is not bare.
    let d = desk::paint_seen(w, h, |c| c.taskbar.open[0] = true, |_| ()).0;
    let mut px: Vec<u32> = d.desk.iter().map(|&s| over(FIELD, s)).collect();
    let windows = [
        (framed(&mut About::new(), left, false, q), left),
        (framed(&mut Terminal::new(), right, true, q), right),
    ];
    for (win, (x0, y0, ww, wh)) in &windows {
        for y in 0..*wh {
            for x in 0..*ww {
                let at = ((y0 + y) * w + x0 + x) as usize;
                px[at] = over(px[at], win[(y * ww + x) as usize]);
                assert_eq!(d.chrome[at] >> 24, 0, "{w}x{h}: chrome over a window at {x},{y}");
            }
        }
    }
    px.iter_mut().zip(&d.chrome).for_each(|(p, &s)| *p = over(*p, s));
    Shot { w, h, px }
}

#[test]
fn two_windows_side_by_side_are_the_ones_looked_at() {
    let _alone = super::frame::alone();
    show(1920, 1080, DRIVERS[0]);
    check(&super::frame::lane("desktop_snap_halves"), &halves(1920, 1080));
    show(3840, 2160, DRIVERS[0]);
    check(&super::frame::lane("desktop_snap_halves"), &halves(3840, 2160));
}
