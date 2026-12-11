// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Terminal World accounts for key events that arrive between frames.

#[path = "../../capsule_terminal/src/world/held.rs"]
mod held;
#[path = "../../capsule_terminal/src/world/taps.rs"]
mod taps;

use nonos_app_skeleton::KEY_RIGHT;
use nonos_scene::Renderer;
use taps::Held;

#[derive(Default)]
struct World {
    held: Held,
    scene: Option<Renderer>,
}

const MS: u64 = 1_000_000;

fn tap(held: &mut Held, start_ms: u64, end_ms: u64) {
    let right = held::bit(KEY_RIGHT);
    held.down(right, start_ms * MS);
    held.up(right, end_ms * MS);
}

fn owed(held: &Held) -> f32 {
    assert_eq!(held.bits, 0);
    let slot = held.owed.iter().find(|&(key, _)| *key == held::RIGHT).expect("right key");
    slot.1
}

#[test]
fn two_taps_between_frames_contribute_their_combined_duration() {
    let mut keys = Held::default();
    tap(&mut keys, 100, 160);
    tap(&mut keys, 180, 270);
    assert!((owed(&keys) - 0.15).abs() < 0.000_1);
}

#[test]
fn a_new_tap_preserves_the_correction_for_a_late_release() {
    let mut world = World::default();
    world.held.down(held::RIGHT, 100 * MS);
    assert_eq!(world.heading(), (1.0, 0.0));
    world.held.walked(240 * MS);
    world.held.up(held::RIGHT, 210 * MS);
    tap(&mut world.held, 220, 290);
    assert!((owed(&world.held) - 0.04).abs() < 0.000_1);
    world.held.clear();
    assert_eq!(world.heading(), (0.0, 0.0));
}

#[test]
fn queued_taps_keep_the_one_second_catchup_bound() {
    let mut keys = Held::default();
    tap(&mut keys, 100, 900);
    tap(&mut keys, 1000, 1800);
    assert_eq!(owed(&keys), 1.0);
}
