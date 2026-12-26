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

//! A click does what the row or the key under it says, on every screen:
//! each spot the frame notes is pressed, and nothing beside them acts.

use nonos_libc::{
    InputEvent, INPUT_KIND_BUTTON_DOWN, INPUT_KIND_BUTTON_UP, INPUT_KIND_KEY_DOWN,
    INPUT_KIND_TOUCH, INPUT_KIND_WHEEL,
};
use setup_screen_proofs::render::screens::draw;
use setup_screen_proofs::server::order::*;
use setup_screen_proofs::server::press::outcome;
use setup_screen_proofs::server::step::Outcome;
use setup_screen_proofs::state::Context;

use nonos_brand::screen::spots::{Press, Spot};

const SIZES: [(u32, u32); 3] = [(1280, 720), (1920, 1080), (3840, 2160)];

fn event(kind: u16, code: u32, x: i32, y: i32) -> InputEvent {
    InputEvent { kind, flags: 0, code, x, y, delta_x: 0, delta_y: 0, timestamp_ns: 0 }
}

fn middle(s: &Spot) -> (i32, i32) {
    ((s.x + s.w / 2) as i32, (s.y + s.h / 2) as i32)
}

/// The context of `step`, drawn once, with its pixels behind it.
fn with<T>(step: u8, (w, h): (u32, u32), f: impl FnOnce(&mut Context) -> T) -> T {
    let mut px = vec![0u32; (w * h) as usize];
    let mut ctx = crate::state::context(px.as_mut_ptr() as u64, w, h, step);
    draw(&ctx);
    f(&mut ctx)
}

fn click(ctx: &mut Context, s: &Spot) -> Option<Outcome> {
    let (x, y) = middle(s);
    outcome(ctx, &event(INPUT_KIND_BUTTON_DOWN, 1, x, y))
}

fn rows(ctx: &Context) -> Vec<Spot> {
    ctx.spots.all().into_iter().filter(|s| matches!(s.press, Press::Row(_))).collect()
}

fn key(ctx: &Context, code: u32) -> Option<Spot> {
    ctx.spots.all().into_iter().find(|s| s.press == Press::Key(code))
}

#[test]
fn a_click_on_a_keyboard_layout_chooses_it_and_next_goes_on() {
    for size in SIZES {
        with(KEYBOARD, size, |ctx| {
            let listed = rows(ctx);
            assert_eq!(listed.len(), 6);
            for i in [3, 0, 5, 2, 2] {
                let spot = rows(ctx)[i];
                let _ = click(ctx, &spot);
                assert_eq!(usize::from(ctx.kbd_sel), i, "{size:?}");
                draw(ctx);
            }
            let next = key(ctx, 0x0D).expect("Next");
            assert!(matches!(click(ctx, &next), Some(Outcome::Advance)));
        });
    }
}

#[test]
fn a_touch_chooses_too_and_a_release_or_another_button_does_not() {
    with(KEYBOARD, SIZES[1], |ctx| {
        let (x, y) = middle(&rows(ctx)[2]);
        for (kind, code) in [(INPUT_KIND_BUTTON_UP, 1), (INPUT_KIND_BUTTON_DOWN, 2)] {
            assert!(outcome(ctx, &event(kind, code, x, y)).is_none());
        }
        assert_eq!(ctx.kbd_sel, 0);
        assert!(outcome(ctx, &event(INPUT_KIND_TOUCH, 1, x, y)).is_some());
        assert_eq!(ctx.kbd_sel, 2);
    });
}

#[test]
fn the_wheel_moves_through_a_list_and_nowhere_else() {
    let turn = |up| InputEvent { delta_y: up, ..event(INPUT_KIND_WHEEL, 0, 0, 0) };
    with(TIME_ZONE, SIZES[0], |ctx| {
        assert!(outcome(ctx, &turn(-1)).is_some());
        assert_eq!(ctx.tz_off, 1);
        assert!(outcome(ctx, &turn(3)).is_some());
        assert_eq!(ctx.tz_off, 0);
    });
    with(PRIVACY, SIZES[0], |ctx| assert!(outcome(ctx, &turn(1)).is_none()));
}

#[test]
fn every_screen_can_be_left_by_a_click_and_its_spots_are_apart_and_on_it() {
    for (w, h) in SIZES {
        for step in KEYBOARD..=REVIEW {
            with(step, (w, h), |ctx| {
                let all = ctx.spots.all();
                assert!(key(ctx, 0x0D).is_some(), "step {step} at {w}x{h}");
                for (i, a) in all.iter().enumerate() {
                    assert!(a.w > 0 && a.h > 0 && a.x + a.w <= w && a.y + a.h <= h, "{step} {a:?}");
                    let (x, y) = middle(a);
                    assert_eq!(ctx.spots.at(x, y), Some(a.press), "{step} {i} {a:?}");
                }
                assert!(outcome(ctx, &event(INPUT_KIND_BUTTON_DOWN, 1, 0, 0)).is_none());
                assert!(outcome(ctx, &event(INPUT_KIND_BUTTON_DOWN, 1, -5, -5)).is_none());
            });
        }
    }
}

#[test]
fn a_press_is_the_key_it_names() {
    for step in KEYBOARD..REVIEW {
        let n = with(step, SIZES[1], |ctx| ctx.spots.all().len());
        for i in 0..n {
            let (kind, clicked) = with(step, SIZES[1], |ctx| {
                let s = ctx.spots.all()[i];
                let out = click(ctx, &s);
                (s.press, (said(out), chosen(ctx)))
            });
            let Press::Key(code) = kind else { continue };
            let pressed = with(step, SIZES[1], |ctx| {
                let out = outcome(ctx, &event(INPUT_KIND_KEY_DOWN, code, 0, 0));
                (said(out), chosen(ctx))
            });
            assert_eq!(clicked, pressed, "step {step}, key {code:#x}");
        }
    }
}

fn said(o: Option<Outcome>) -> &'static str {
    match o {
        Some(Outcome::Advance) => "next",
        Some(Outcome::Back) => "back",
        Some(Outcome::Stay) => "stay",
        Some(Outcome::Edit(_)) => "edit",
        Some(Outcome::DeferLock) => "defer",
        None => "nothing",
    }
}

fn chosen(ctx: &Context) -> (u8, i8, u8, u64, u8, u8) {
    (ctx.kbd_sel, ctx.tz_off, ctx.mode_sel, ctx.walls_kept, ctx.apps_off, ctx.local_sel)
}

#[test]
fn a_review_line_opens_the_screen_of_its_answer() {
    with(REVIEW, SIZES[1], |ctx| {
        for code in 0x31..=0x39 {
            let line = key(ctx, code).expect("a line");
            assert!(matches!(click(ctx, &line), Some(Outcome::Edit(c)) if c == code));
        }
    });
}
