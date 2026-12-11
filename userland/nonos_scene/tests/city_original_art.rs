// NONOS Operating System
// SPDX-License-Identifier: AGPL-3.0-or-later

use nonos_scene::{Inputs, Renderer};

#[test]
fn the_street_keeps_the_original_neon_and_catwalk_palette() {
    let mut street = Renderer::new(1920 / 5, 1080 / 10);
    let inputs = Inputs {
        windows: [1.0, 0.8, 0.4, 1.0, 0.6, 1.0],
        lamps: [1.0, 0.6],
        release: 0,
        cpu: 0.6,
        jobs: 1,
        apps: 2,
        net: 2,
    };
    for _ in 0..39 {
        street.frame(&inputs, 0.1);
    }
    let frame = street.frame(&inputs, 0.1);
    for color in [[250, 35, 190], [0, 238, 255], [147, 95, 161]] {
        assert!(frame.iter().any(|cell| cell.px.contains(&color)), "{color:?}");
    }
}
