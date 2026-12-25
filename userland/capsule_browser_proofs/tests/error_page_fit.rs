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

//! The page a tab shows when a load fails reads whole at the largest text
//! size: it is laid out again at the page area's width in CSS px, as it
//! was first built, so every line is drawn inside the window and wraps
//! there, none clipped at its right edge. Laid out at the window's width
//! in device px, as the window once did, its lines ran up to twice as
//! wide as the window and were cut. In high contrast it takes the theme's
//! black ground, white words and yellow links, held to a golden; in any
//! other theme it keeps the dark look it had. Its own
//! binary: the scale, the text size and the theme are the process's.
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
use capsule_browser_proofs::browser::layout::boxmodel::{css_px, device_px};
use capsule_browser_proofs::browser::layout::doc::RenderDocument;
use nonos_app_skeleton::{font_advance, PaintBuffer};
use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::font::ttf::text_scale;
use nonos_toolkit::theme::schemes::HIGH_CONTRAST;
use nonos_toolkit::theme::{store, theme_of};

use golden::check;
use shot::Shot;

/// A reason as long as the ones a refused certificate or a lost network
/// give, with a word too long to break in the middle of it.
const SAID: &str = "The connection to shop.example closed before the page arrived. \
    Try again in a minute. Reference: connection-reset-while-reading.";

/// The device px of the right edge of the widest run on `doc`.
fn right(doc: &RenderDocument) -> i32 {
    doc.lines
        .iter()
        .flat_map(|l| &l.spans)
        .map(|s| device_px((s.x + s.w) as i32))
        .max()
        .unwrap_or(0)
}

/// `doc` painted on a `w`x`h` tab.
fn painted(doc: &RenderDocument, w: u32, h: u32) -> Shot {
    let mut px = vec![0u32; (w * h) as usize];
    let mut fb = PaintBuffer { pixels: &mut px, stride_words: w, width: w, height: h };
    paint_doc(Some(doc), "", 0, &mut fb);
    Shot { w, h, px }
}

/* One test: the scale, the text size and the theme are one setting each. */
#[test]
fn the_error_page_wraps_inside_the_window_at_the_largest_text_size() {
    set_scale(4);
    store::replace(theme_of(0, true));
    text_scale::set_steps(text_scale::step_count() - 1);
    let (w, h) = (640u32, 480u32);
    let css_w = css_px(w as i32) as u32;
    assert!(css_w < w, "the largest text size zooms the page: {css_w} CSS px of {w}");
    /* As the tab builds it, then as the window fits it before each paint. */
    let mut doc = render_error(SAID, css_w);
    assert!(!doc.fit(css_w, font_advance()), "already at the page area's width");
    assert!(right(&doc) <= w as i32, "every run inside the window: {} > {w}", right(&doc));
    assert!(doc.lines.len() >= 5, "the reason wraps over lines: {}", doc.lines.len());
    /* What a width in device px did: runs drawn past the window. */
    let mut wide = render_error(SAID, css_w);
    assert!(wide.fit(w, font_advance()));
    assert!(right(&wide) > w as i32, "the old width spills: {} <= {w}", right(&wide));
    /* Fitted back, it reads whole again. */
    assert!(wide.fit(css_w, font_advance()));
    assert_eq!(right(&wide), right(&doc));
    let shot = painted(&doc, w, h);
    let (ground, ink) = (HIGH_CONTRAST.bg, HIGH_CONTRAST.text);
    assert_eq!((ground, ink), (0xFF00_0000, 0xFFFF_FFFF), "high contrast's own colours");
    assert_eq!(shot.px[0], ground, "the page takes the theme's ground");
    let words = shot.px.iter().filter(|&&c| c == ink).count();
    assert!(words > 2000, "the words are drawn in the theme's ink: {words} pixels");
    let past = (0..h).any(|y| shot.px[(y * w + w - 1) as usize] != ground);
    assert!(!past, "nothing reaches the window's last column");
    check("error_page_largest_high_contrast", &shot);
    /* Out of high contrast the page keeps its own dark look. */
    store::replace(theme_of(0, false));
    assert_eq!(painted(&doc, w, h).px[0], 0xFF18_1B20);
    text_scale::set_steps(1);
}

/* The window fits the page to the page area's width in CSS px before each
 * paint, never to its own width in device px. */
#[test]
fn the_window_fits_the_page_to_the_page_area_in_css_px() {
    let paint = include_str!("../../capsule_browser/src/browser/app/paint.rs");
    assert!(paint.contains("let css_w = state.css_viewport().0;"));
    assert!(paint.contains("d.fit(css_w, nonos_app_skeleton::font_advance())"));
    assert!(!paint.contains("reflow(fb.width"), "no layout at the window's device width");
}
