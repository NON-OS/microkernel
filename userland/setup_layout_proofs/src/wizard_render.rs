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

use crate::server::order::{APPEARANCE, KEYBOARD, MODE, NAME, PRIVACY, REVIEW};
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
