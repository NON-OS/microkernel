// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Pointer events outside the drawn Terminal Street cannot change the route.

extern crate alloc;
extern crate self as nonos_libc;

use nonos_app_skeleton::{InputEvent, InputKind};
use nonos_scene::{Renderer, Spot};

mod slice {
    pub mod bytes {
        pub fn debug_line(_: &[u8]) -> i64 {
            0
        }
    }
}

#[path = "terminal_world_pointer/world.rs"]
mod world;

fn press(x: i32, y: i32) -> InputEvent {
    InputEvent {
        kind: InputKind::ButtonDown,
        code: 1,
        flags: 0,
        x,
        y,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    }
}

#[test]
fn the_unpainted_margin_cannot_redirect_a_walk() {
    let mut street = world::World::painted();
    assert!(street.press(&press(350, 659)));
    let goal = Some((64.0, Some(Spot::Console)));
    assert_eq!(street.destination(), goal);
    for event in [press(1000, -1), press(1000, 660), press(1215, 330)] {
        assert!(!street.press(&event));
        assert_eq!(street.destination(), goal);
    }
}
