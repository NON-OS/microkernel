// NONOS Operating System (AGPL-3.0-or-later)
//! The hint bar at each text size: a key stays as far from its label, and a
//! pair from the next, as the words have grown, so at the largest text the
//! bar still reads as keys and what they do.

use nonos_toolkit::design::scale::set_scale;
use nonos_toolkit::ttf::text_scale::{scale_of, set_steps, step_count, ONE};
use nonos_toolkit::widgets::Rect;

use crate::footer::hint_boxes;
use crate::footer::hint_sets::{hints, Mode};
use crate::strip_boxes::serial;

/// The gap after each key and after each label but the last.
fn gaps(steps: u8) -> (Vec<u32>, Vec<u32>) {
    set_steps(steps);
    let boxes = hint_boxes(Rect { x: 0, y: 0, w: 8000, h: 40 }, hints(Mode::Prompt));
    let near = boxes.iter().map(|(k, l)| l.x - (k.x + k.w)).collect();
    let apart = boxes.windows(2).map(|p| p[1].0.x - (p[0].1.x + p[0].1.w)).collect();
    (near, apart)
}

#[test]
fn the_hint_gaps_grow_with_the_text_size() {
    let _g = serial();
    set_scale(4);
    let (near1, apart1) = gaps(1);
    for steps in 0..step_count() {
        let (near, apart) = gaps(steps);
        let grown = |px: u32| (u64::from(px) * u64::from(scale_of(steps)) / u64::from(ONE)) as u32;
        assert!(near.iter().all(|&g| g == grown(near1[0])), "{steps}: {near:?}");
        assert!(apart.iter().all(|&g| g == grown(apart1[0])), "{steps}: {apart:?}");
    }
    set_steps(1);
}
