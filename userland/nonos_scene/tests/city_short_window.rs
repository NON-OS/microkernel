// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Street movement remains visible when the Terminal window is short.

use nonos_scene::{Inputs, Renderer};

#[test]
fn the_figure_remains_on_screen_in_a_short_window() {
    let cols = 384;
    let at_feet = |rows, y: usize, direction| {
        let mut street = Renderer::new(cols, rows);
        street.walk(direction, 0.0, 0.25);
        let frame = street.frame(&Inputs::default(), 0.5);
        (y - 7..=y)
            .flat_map(|sample| {
                let row = sample / 2 * cols;
                frame[row + 76..row + 148].iter().map(move |cell| cell.px[sample % 2])
            })
            .collect::<Vec<_>>()
    };

    let west = at_feet(108, 192, -1.0);
    let east = at_feet(108, 192, 1.0);
    assert_ne!(west, east, "walking moves the feet in the full-height view");
    assert_eq!(at_feet(12, 18, -1.0), west, "the short view shows the feet walking west");
    assert_eq!(at_feet(12, 18, 1.0), east, "the short view shows the feet walking east");
}
