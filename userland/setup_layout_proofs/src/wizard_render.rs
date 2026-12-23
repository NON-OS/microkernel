// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//! Paint the production setup chrome at the two evidence resolutions.

use crate::screen::{canvas, layout};
use canvas::Canvas;

#[path = "../../capsule_setup_wizard/src/render/chrome.rs"]
mod chrome;
pub(crate) use chrome::{escape, LIST, PLAIN};

use crate::server::order::{APPEARANCE, KEYBOARD, MODE, NAME, PHASE_NAMES, PRIVACY, REVIEW};
use std::fmt::Write as _;
use std::path::Path;

#[test]
fn phase_chrome_matches_at_1080p_and_4k() {
    let mut got = String::new();
    for (width, height) in [(1920, 1080), (3840, 2160)] {
        let l = layout::layout(width, height);
        let mut pixels = vec![crate::palette::INK; (width * height) as usize];
        for step in [KEYBOARD, NAME, MODE, PRIVACY, APPEARANCE, REVIEW] {
            pixels.fill(crate::palette::INK);
            chrome::rail(&mut Canvas::new(&mut pixels, width as usize, l), step);
            chrome::keys(&mut Canvas::new(&mut pixels, width as usize, l), LIST, "");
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
        let mut pixels = vec![crate::palette::INK; (width * height) as usize];
        for step in [KEYBOARD, NAME, MODE, PRIVACY, APPEARANCE, REVIEW] {
            pixels.fill(crate::palette::INK);
            chrome::rail(&mut Canvas::new(&mut pixels, width as usize, l), step);
            for (i, phase) in PHASE_NAMES.iter().enumerate() {
                let top = l.rail_y + i as u32 * l.rail_step;
                let peaks = strokes(&pixels, &l, top);
                assert!(!peaks.is_empty(), "{width}x{height}, {phase} is drawn");
                for (column, contrast) in peaks.into_iter().enumerate() {
                    assert!(
                        contrast >= 4.5,
                        "{width}x{height}, active step {step}, {phase} stroke {column}: {contrast:.2}:1"
                    );
                }
            }
        }
    }
}

/// The brightest ink of each run of columns with ink in them; that leaves
/// out the weak anti-alias coverage at the edge of a stroke.
fn strokes(pixels: &[u32], l: &layout::Layout, top: u32) -> Vec<f64> {
    let mut peaks = Vec::new();
    let mut peak: f64 = 0.0;
    let right = l.col_x - l.reach;
    for x in l.edge..=right {
        let column = if x == right {
            0.0
        } else {
            (top..top + l.rail_step)
                .map(|y| pixels[(y * l.width + x) as usize])
                .filter(|&p| p != crate::palette::INK)
                .map(contrast_on_ink)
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

fn contrast_on_ink(pixel: u32) -> f64 {
    let light = |pixel: u32| {
        let linear = |shift| {
            let v = f64::from(pixel >> shift & 0xFFu32) / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(16) + 0.7152 * linear(8) + 0.0722 * linear(0) + 0.05
    };
    light(pixel) / light(crate::palette::INK)
}
