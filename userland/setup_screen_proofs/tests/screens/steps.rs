// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Render every setup screen and the masked lock entry into reference frames.

use setup_screen_proofs::render::screens::draw;
use setup_screen_proofs::server::order::*;
use setup_screen_proofs::state::Context;

use crate::golden::check;
use crate::shot::Shot;

/// Step `step` drawn at `w` by `h`, after `tweak` sets the context.
pub fn frame(step: u8, w: u32, h: u32, tweak: impl FnOnce(&mut Context)) -> Shot {
    let mut px = vec![0u32; (w * h) as usize];
    let mut ctx = crate::state::context(px.as_mut_ptr() as u64, w, h, step);
    tweak(&mut ctx);
    draw(&ctx);
    drop(ctx);
    Shot { w, h, px: px.iter().map(|p| p | 0xFF00_0000).collect() }
}

const STEPS: [(u8, &str); 14] = [
    (KEYBOARD, "keyboard"),
    (TIME_ZONE, "time_zone"),
    (NAME, "name"),
    (HOST, "host"),
    (LOCK, "lock"),
    (MODE, "mode"),
    (NETWORK, "network"),
    (ROUTE, "route"),
    (PRIVACY, "privacy"),
    (APPEARANCE, "appearance"),
    (QWEN, "qwen"),
    (APPS, "apps"),
    (LOCAL_SOFTWARE, "software"),
    (REVIEW, "review"),
];

const MODES: [(u32, u32); 2] = [(1920, 1080), (3840, 2160)];

#[test]
fn every_step_draws_and_keeps_its_golden() {
    for (w, h) in MODES {
        for (index, (step, name)) in STEPS.into_iter().enumerate() {
            assert_eq!(usize::from(step), index);
            let shot = frame(step, w, h, |_| {});
            let name = format!("setup_{:02}_{name}", step + 1);
            assert!(shot.px.iter().any(|&p| p & 0xFF_FFFF > 0x40_4040), "{name} draws");
            check(&name, &shot);
        }
    }
}

#[test]
fn equal_length_passphrases_paint_identically() {
    for (w, h) in MODES {
        let typed = |text: &str| {
            frame(LOCK, w, h, |ctx| {
                for ch in text.chars() {
                    let _ = ctx.lock.new.push(ch);
                }
            })
        };
        let first = typed("river and stone");
        let second = typed("ocean and shore");
        assert!(first.px == second.px, "typed characters changed the frame at {w}x{h}");
        check("setup_05_lock_typed", &first);
    }
}

#[test]
fn the_question_asked_for_in_settings_says_so_and_keeps_its_golden() {
    use setup_screen_proofs::consent::mark::Why;
    use setup_screen_proofs::server::ask::asking;
    for (w, h) in MODES {
        let asked = frame(LOCAL_SOFTWARE, w, h, |ctx| {
            let c =
                asking(core::mem::replace(ctx, crate::state::context(0, 0, 0, 0)), 0, Why::Marked);
            assert!(c.asked_in_settings && c.asking_again == Some(0) && c.local_sel == 0);
            *ctx = c;
        });
        let refused = frame(LOCAL_SOFTWARE, w, h, |ctx| {
            let c =
                asking(core::mem::replace(ctx, crate::state::context(0, 0, 0, 0)), 0, Why::Refused);
            assert!(!c.asked_in_settings);
            *ctx = c;
        });
        assert!(asked.px != refused.px, "the two reasons read differently at {w}x{h}");
        check("setup_13_software_asked", &asked);
    }
}
