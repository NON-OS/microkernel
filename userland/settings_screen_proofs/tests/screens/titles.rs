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

//! Every app's window title whole at every text size, on the 1024x768
//! canvas of a screen with no GPU and on 3840x2160: each window opened as the
//! runner opens it (its manifest, scaled and fitted to the screen, which
//! narrows a window wider than the screen), its frame drawn, and no title
//! cut with an ellipsis. Settings' title shares its bar with the search
//! field. The titles and widths are the manifests' own; the Terminal's and
//! the Browser's accessories change with what they show and are left out.

use nonos_app_skeleton::runner::chrome::{learn_display, quarters_for};
use nonos_app_skeleton::runner::fit_rule::fit_manifest;
use nonos_app_skeleton::PaintBuffer;
use nonos_toolkit::decorations::{
    draw_frame_at, frame_rect_at, titlebar_h_at, window_for, DecorationHit, FrameState,
};
use nonos_toolkit::design::scale::scale;
use nonos_toolkit::font::ttf::text_scale;
use nonos_toolkit::text::watch;
use settings_screen_proofs::settings::manifest::manifest;

use crate::golden::check;
use crate::shot::Shot;

const CANVASES: [(u32, u32); 2] = [(1024, 768), (3840, 2160)];

/// Each app's title, its window at one to one, and the width of the field
/// it keeps in its title bar, at one to one.
fn apps() -> Vec<(&'static str, u32, u32)> {
    let framed = |w: u32| window_for(w, 1).0;
    vec![
        ("NØNOS Settings", 760, 236),
        ("File Manager", 1200, 0),
        ("NØNOS Processes", 1240, 0),
        ("City", framed(1280), 0),
        ("NØNOS Proofs", 1280, 0),
        ("NØNOS Marketplace", 1000, 0),
        ("Images", 720, 0),
        ("Install NØNOS", 760, 0),
        ("markdown viewer", 680, 0),
        ("Prove this device", framed(760), 0),
        ("qr generator", 420, 0),
        ("Terminal", 1240, 0),
        ("Text Editor", 1680, 0),
        ("NONOS Wallet", 1280, 0),
        ("2048", framed(360), 0),
        ("Hello NONOS", framed(360), 0),
        ("GUI Demo", framed(380), 0),
    ]
}

pub fn every_window_title_is_whole_at_every_text_size() {
    let mut cut = Vec::new();
    for (dw, dh) in CANVASES {
        for step in 0..text_scale::step_count() {
            text_scale::set_steps(step);
            learn_display(dw, dh);
            let q = quarters_for(dw, dh);
            for (title, width, accessory) in apps() {
                let mut m = manifest();
                (m.title, m.width) = (title.as_bytes(), scale().px(width));
                let fitted = fit_manifest(m, dw, dh, 0);
                // The title bar is all the title needs; the height only bounds the frame.
                let (w, h) = (fitted.width, fitted.height.min(scale().px(240)));
                let mut px = vec![0u32; (w * h) as usize];
                let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
                let _ = watch::take();
                let state = FrameState { hover: DecorationHit::None, focused: true };
                draw_frame_at(&mut fb, false, title.as_bytes(), state, scale().px(accessory), q);
                for (kind, text) in watch::take() {
                    cut.push(format!(
                        "{dw}x{dh} text step {step}: {title} in {w} px: {kind:?} {text:?}"
                    ));
                }
            }
        }
    }
    text_scale::set_steps(1);
    assert!(cut.is_empty(), "{} titles cut:\n{}", cut.len(), cut.join("\n"));
}

/* Settings' title bar at the largest text size, title and search field, as
 * kept: the frame's top, from its edge to under the bar. */
pub fn the_settings_title_bar_at_the_largest_size_matches_its_goldens() {
    text_scale::set_steps(text_scale::step_count() - 1);
    for (dw, dh) in CANVASES {
        learn_display(dw, dh);
        let q = quarters_for(dw, dh);
        let mut m = manifest();
        m.width = scale().px(m.width);
        let fitted = fit_manifest(m, dw, dh, 0);
        let (w, h) = (fitted.width, fitted.height.min(scale().px(240)));
        let mut px = vec![0u32; (w * h) as usize];
        let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
        let _ = watch::take();
        let state = FrameState { hover: DecorationHit::None, focused: true };
        draw_frame_at(&mut fb, false, m.title, state, scale().px(236), q);
        assert!(watch::take().is_empty(), "{dw}x{dh}: the title is cut");
        let f = frame_rect_at(w, h, false, q);
        let bottom = (f.y + titlebar_h_at(q) + 2).min(h);
        let px = px[(f.y * w) as usize..(bottom * w) as usize].to_vec();
        check("settings_title_bar_largest", &Shot { w, h: bottom - f.y, px });
    }
    text_scale::set_steps(1);
}
