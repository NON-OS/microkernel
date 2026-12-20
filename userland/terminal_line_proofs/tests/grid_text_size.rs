// NONOS Operating System (AGPL-3.0-or-later)
//! The text grid at every text size up to 200%, on every display scale and
//! zoom: a row is never shorter than the line of text drawn in it, so lines
//! do not overlap, and at the usual size each row is its 1x height scaled
//! once. Its own binary, so setting the scale and the text size races no
//! other test.

use nonos_toolkit::design::scale::{scale, set_scale};
use nonos_toolkit::font::ttf::{line_height, text_scale};
use nonos_toolkit::paint::PaintBuffer;
use terminal_line_proofs::metrics::Metrics;

fn metrics(zoom: u32) -> Metrics {
    let mut px = vec![0u32; 64];
    Metrics::new(&PaintBuffer { pixels: &mut px, stride_words: 8, width: 8, height: 8 }, zoom)
}

#[test]
fn every_row_holds_its_line_at_every_text_size() {
    set_scale(4);
    text_scale::set_steps(1);
    let usual: Vec<u32> = (1..=6).map(|z| metrics(z).lh).collect();
    for q in [4, 5, 6, 8] {
        set_scale(q);
        for (z, lh1) in (1..=6).zip(&usual) {
            text_scale::set_steps(1);
            assert_eq!(metrics(z).lh, scale().px(*lh1), "q={q} zoom={z}: the usual size moved");
            for steps in 0..text_scale::step_count() {
                text_scale::set_steps(steps);
                let m = metrics(z);
                let line = line_height(m.px).max(0) as u32;
                assert!(line <= m.lh, "q={q} zoom={z} text size {steps}: {line} in a {} row", m.lh);
            }
        }
    }
    text_scale::set_steps(1);
    set_scale(4);
}
