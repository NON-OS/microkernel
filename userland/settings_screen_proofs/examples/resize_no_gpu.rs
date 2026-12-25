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

//! A window resized with no graphics card, on the host: the Settings window
//! the runner opens on a 1024x768 canvas and on 3840x2160, made larger and
//! smaller a step a frame from its corner, and at each size what the
//! processor draws before the compositor shows it: the window's frame
//! (shadow, ground, edge, title bar, title, controls) and the app's whole
//! content at the new size. Run it with --release on one core:
//!
//!     taskset -c 0 cargo run --release --example resize_no_gpu [steps]
//!
//! One line a canvas and part, median and 99th percentile:
//!
//!     resize no gpu 1024x768 frame: median 0.40 ms, 99th 0.52 ms

use std::time::Instant;

use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for};
use nonos_app_skeleton::runner::fit_rule::fit_manifest;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::decorations::{content_rect_at, draw_frame_at, DecorationHit, FrameState};
use nonos_toolkit::design::scale::scale;
use settings_screen_proofs::settings::manifest::manifest;
use settings_screen_proofs::settings::paint::paint;
use settings_screen_proofs::settings::state::state_new;

const CANVASES: [(u32, u32); 2] = [(1024, 768), (3840, 2160)];

fn spread(mut t: Vec<f64>) -> (f64, f64) {
    t.sort_by(|a, b| a.total_cmp(b));
    (t[(t.len() - 1) / 2], t[(t.len() - 1) * 99 / 100])
}

fn main() {
    let steps: u32 = std::env::args().nth(1).and_then(|n| n.parse().ok()).unwrap_or(240);
    for (dw, dh) in CANVASES {
        learn_display(dw, dh);
        let q = quarters_for(dw, dh);
        let mut m = manifest();
        (m.width, m.height) = (scale().px(m.width), scale().px(m.height));
        let base = fit_manifest(m, dw, dh, 0);
        let (w0, h0) = (base.width, base.height);
        let mut px = vec![0u32; (w0 * 2 * h0 * 2) as usize];
        let mut s = state_new();
        let (mut frame, mut content) = (Vec::new(), Vec::new());
        for i in 0..steps {
            // A corner drag of 8 points a frame, out to half again and back.
            let d = scale().px(8) * (i % 60);
            let (w, h) = (w0 * 3 / 4 + d, h0 * 3 / 4 + d * h0 / w0);
            let pixels = &mut px[..(w * h) as usize];
            let mut fb = PaintBuffer { pixels, stride_words: w, width: w, height: h };
            let state = FrameState { hover: DecorationHit::None, focused: true };
            let t = Instant::now();
            draw_frame_at(&mut fb, false, m.title, state, scale().px(236), q);
            frame.push(t.elapsed().as_secs_f64() * 1e3);
            let c = content_rect_at(w, h, false, q);
            (s.win_w, s.win_h) = (c.w, c.h);
            let mut inner = vec![0u32; (c.w * c.h) as usize];
            let t = Instant::now();
            paint(
                &s,
                &mut PaintBuffer { pixels: &mut inner, stride_words: c.w, width: c.w, height: c.h },
            );
            content.push(t.elapsed().as_secs_f64() * 1e3);
        }
        for (part, t) in [("frame", frame), ("content", content)] {
            let (med, p99) = spread(t);
            println!("resize no gpu {dw}x{dh} {part}: median {med:.2} ms, 99th {p99:.2} ms");
        }
    }
}
