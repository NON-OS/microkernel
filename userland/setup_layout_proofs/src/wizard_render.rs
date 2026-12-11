// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Paint the production setup chrome at the two evidence resolutions.

use crate::palette;
pub use crate::wizard_layout as layout;

#[path = "../../capsule_install/brand/src/frame.rs"]
mod frame;
#[path = "../../capsule_install/brand/src/mark.rs"]
mod mark;
#[path = "../../capsule_install/brand/src/pixels.rs"]
mod pixels;
pub use frame::emblem;

#[path = "../../capsule_setup_wizard/src/render/chrome.rs"]
mod chrome;
pub(crate) use chrome::linear_footer;

use crate::server::order::{APPEARANCE, KEYBOARD, MODE, NAME, PHASE_NAMES, PRIVACY, REVIEW};
use std::fmt::Write as _;
use std::path::Path;

#[test]
fn phase_chrome_matches_at_1080p_and_4k() {
    let mut got = String::new();
    for (width, height) in [(1920, 1080), (3840, 2160)] {
        let l = layout::layout(width, height);
        let mut pixels = vec![crate::palette::GROUND; (width * height) as usize];
        for step in [KEYBOARD, NAME, MODE, PRIVACY, APPEARANCE, REVIEW] {
            pixels.fill(crate::palette::GROUND);
            chrome::panel(&mut pixels, width as usize, &l, step);
            chrome::phase_marker(&mut pixels, width as usize, &l, step);
            let digest = pixels.iter().fold(0xcbf2_9ce4_8422_2325u64, |hash, &pixel| {
                pixel
                    .to_le_bytes()
                    .iter()
                    .fold(hash, |h, &b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3))
            });
            writeln!(got, "{width}x{height} {step:02} {digest:016x}").unwrap();
        }
    }
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("phase-chrome.golden");
    if std::env::var("SETUP_GOLDEN").as_deref() == Ok("update") {
        std::fs::write(&file, &got).unwrap();
    }
    assert_eq!(std::fs::read_to_string(file).unwrap(), got);
}

#[test]
fn each_phase_glyph_has_a_readable_stroke() {
    // O-T6 holds the rendered text against its ground to 4.5:1.
    for (width, height) in [(1920, 1080), (3840, 2160)] {
        let l = layout::layout(width, height);
        let mut pixels = vec![crate::palette::GROUND; (width * height) as usize];
        for step in [KEYBOARD, NAME, MODE, PRIVACY, APPEARANCE, REVIEW] {
            pixels.fill(crate::palette::GROUND);
            chrome::panel(&mut pixels, width as usize, &l, step);
            for (i, phase) in PHASE_NAMES.iter().enumerate() {
                let top = l.steps_y + i as u32 * l.step_h;
                let peaks = glyph_strokes(&pixels, &l, top);
                let glyphs = 2 + phase.bytes().filter(|&b| b != b' ').count();
                assert_eq!(peaks.len(), glyphs, "{width}x{height}, {phase}: every glyph fits");
                for (column, contrast) in peaks.into_iter().enumerate() {
                    assert!(
                        contrast >= 4.5,
                        "{width}x{height}, active step {step}, {phase} glyph {column}: {contrast:.2}:1"
                    );
                }
            }
        }
    }
}

/// Each tracked glyph has its own columns. The brightest ink in those
/// columns excludes weak anti-alias coverage at its perimeter.
fn glyph_strokes(pixels: &[u32], l: &layout::Layout, top: u32) -> Vec<f64> {
    let mut peaks = Vec::new();
    let mut peak: f64 = 0.0;
    for x in l.steps_x..=l.panel_w {
        let column = if x == l.panel_w {
            0.0
        } else {
            (top..top + l.step_h)
                .map(|y| pixels[(y * l.width + x) as usize])
                .filter(|&p| p != crate::palette::GROUND)
                .map(contrast_on_black)
                .fold(0.0, f64::max)
        };
        if column == 0.0 && peak != 0.0 {
            peaks.push(peak);
            peak = 0.0;
        } else {
            peak = peak.max(column);
        }
    }
    peaks
}

fn contrast_on_black(pixel: u32) -> f64 {
    let linear = |shift| {
        let v = f64::from(pixel >> shift & 0xFFu32) / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    (0.2126 * linear(16) + 0.7152 * linear(8) + 0.0722 * linear(0) + 0.05) / 0.05
}
