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
//! Finished towers laid from kept sprites (city_neon tower_kept.rs) give
//! the G-buffer drawing every tower straight in gives: frame after frame of
//! the 16-agent log, with sprites kept across frames, at four distances
//! and with the view moved between frames, as ticks, ages and warmth
//! move, every buffer the same.

use city_neon::iso::TILE;
use city_neon::Neon;
use city_proofs::{replay, TERMINAL16};

fn same(a: &Neon, b: &Neon) -> bool {
    a.g.albedo == b.g.albedo
        && a.g.emit == b.g.emit
        && a.g.depth == b.g.depth
        && a.g.kind == b.g.kind
        && a.g.lift == b.g.lift
}

#[test]
fn kept_towers_draw_the_frame_straight_towers_do() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    for out in 0..4u32 {
        let (mut kept, mut straight) = (Neon::new(), Neon::new());
        straight.kept.straight = true;
        for i in 0..36u64 {
            // Steps of 97 ms move the flicker tick; every sixth step jumps
            // 1.7 s, so ages and the warmth of recent work move too.
            let now = city.t_ms + 60_000 + i * 97 + (i / 6) * 1_700;
            let centre = (TILE * 4 + (i as i64 % 5) * 7, TILE * 4 - (i as i64 % 3) * 11);
            kept.render(&city, now, centre, out, 320, 180);
            straight.render(&city, now, centre, out, 320, 180);
            assert!(same(&kept, &straight), "frame {i} at out {out}");
            assert_eq!(kept.out, straight.out, "lit the same, frame {i} at out {out}");
        }
    }
}

/// A view held still: once every tower in it has its sprite, the kept
/// still scene is copied in and only its flicker moves, tick by tick; and
/// when work warms a tower or ages stain it, the scene is laid again. Every
/// frame equal to drawing it all afresh.
#[test]
fn the_kept_still_scene_draws_the_frame_straight_drawing_does() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    for out in [0u32, 1, 2] {
        let (mut kept, mut straight) = (Neon::new(), Neon::new());
        straight.kept.straight = true;
        for i in 0..90u64 {
            let now = city.t_ms + 60_000 + i * 61 + (i / 30) * 9_000;
            kept.render(&city, now, (TILE * 4, TILE * 4), out, 320, 180);
            straight.render(&city, now, (TILE * 4, TILE * 4), out, 320, 180);
            assert!(same(&kept, &straight), "frame {i} at out {out}");
            assert_eq!(kept.out, straight.out, "lit the same, frame {i} at out {out}");
        }
    }
}

#[test]
fn a_still_scene_cannot_be_laid_into_an_empty_buffer() {
    use city_neon::{gbuf::Gbuf, iso::View, still::Still, tower_kept::Kept};
    let mut g = Gbuf::new(0, 0);
    let view = View { ox: 0, oy: 0, out: 0 };
    let laid = Still::default().lay(&mut g, &view, &[], &mut Kept::default(), |_, _| {});
    assert!(!laid, "nothing to lay, so the frame draws the scene afresh");
}

/// One view zoomed in and out between frames, and the records' clock
/// jumped minutes at a time, so a kept sprite is held across a change of
/// distance and of its tower's look: every frame equal to drawing it all
/// afresh, never a sprite drawn for another distance or an older look.
#[test]
fn kept_towers_follow_a_change_of_distance_and_of_look() {
    let city = replay(TERMINAL16).expect("the recorded log reads");
    let (mut kept, mut straight) = (Neon::new(), Neon::new());
    straight.kept.straight = true;
    for (i, out) in [0u32, 0, 1, 1, 2, 1, 0, 3, 3, 0, 2, 2].into_iter().enumerate() {
        let now = city.t_ms + 60_000 + i as u64 * 240_000;
        kept.render(&city, now, (TILE * 4, TILE * 4), out, 320, 180);
        straight.render(&city, now, (TILE * 4, TILE * 4), out, 320, 180);
        assert!(same(&kept, &straight), "frame {i} at out {out}");
        assert_eq!(kept.out, straight.out, "lit the same, frame {i} at out {out}");
    }
}
