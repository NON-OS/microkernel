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

/*
 * The full-screen loop: a key goes to the key router of the window, a tick moves
 * the write on by one budget, and the frame is drawn when either changed
 * something. While a disk is written a key waits at most a millisecond and
 * the screen is drawn every BUSY_FRAME_MS, so painting never holds it up.
 * While the disk list waits for a disk a key waits a quarter second, so
 * the list is looked at again on time with no key pressed, and so it does
 * until the store has loaded and the picture behind the screens is read.
 * A commit the compositor missed is made again soon, key or no key.
 */

use alloc::vec;
use nonos_app_skeleton::clients::compositor::scene_remove;
use nonos_app_skeleton::{EventOutcome, InputKind, KEY_ENTER};
use nonos_libc::{ipc_recv_from, mk_exit, mk_time_millis};

use super::draw::{busy, draw, next};
use super::grab::{grab_keyboard, subscribe_keys};
use super::input::{parse, DELIVERY_LEN};
use super::open::open;
use super::start::start;
use super::wait::{ask_grab, wait_ms, Due};
use crate::install::event::on_event;
use crate::install::job::tick;
use crate::install::said::{enter_did_nothing, keyboard, lines, say, Said};
use crate::install::state::State;
use crate::install::survey::{poll, watching};

const BUSY_FRAME_MS: i64 = 50;

pub fn run() -> ! {
    let mut s = start();
    let mut state = State::new();
    let (mut rid, mut held, mut drawn, mut asked) = (4u32, false, 0i64, 0i64);
    let _ = subscribe_keys(s.router, next(&mut rid));
    open(&mut state, |st| draw(st, &mut s, &mut rid));
    let mut said = Said::default();
    say(&lines(&state, &mut said));
    let mut rx = vec![0u8; DELIVERY_LEN.max(64)];
    loop {
        let now = mk_time_millis();
        if ask_grab(held, now, asked) {
            asked = now;
            let was = held;
            held = grab_keyboard(s.router, next(&mut rid));
            say(keyboard(was, held).as_slice());
        }
        let wait = wait_ms(Due {
            busy: busy(&state),
            keyboard: !held,
            commit: s.commits.owed(),
            watch: watching(&state) || s.art_due,
        });
        let mut sender = 0u32;
        let n = ipc_recv_from(0, &mut rx[..], wait, &mut sender, None);
        let key = if n > 0 { parse(&rx[..n as usize]) } else { None };
        let outcome = key.map_or(EventOutcome::Idle, |e| on_event(&mut state, e));
        let enter = key.is_some_and(|e| e.kind == InputKind::KeyDown && e.code == KEY_ENTER);
        if enter && outcome == EventOutcome::Idle {
            say(&[enter_did_nothing(&state)]);
        }
        if outcome == EventOutcome::Close {
            let _ = scene_remove(s.compositor, next(&mut rid), 0);
            mk_exit(0);
        }
        let art = !busy(&state) && s.read_art();
        let stepped = tick(&mut state) | poll(&mut state) | art | s.commits.owed();
        say(&lines(&state, &mut said));
        let now = mk_time_millis();
        let due = !busy(&state) || now.wrapping_sub(drawn) >= BUSY_FRAME_MS;
        if outcome == EventOutcome::Repaint || (stepped && due) {
            draw(&state, &mut s, &mut rid);
            drawn = now;
        }
    }
}
