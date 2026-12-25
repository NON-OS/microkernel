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

//! The lid and brightness keys through the shell's own path, as the input
//! router hands them: the key's code into `system_keys::key`, the shell's
//! handler, and the compositor asked over the wire, here answered by a
//! compositor of the test's that keeps what it was asked. Closing the lid
//! asks for the screen dark once and says it stayed on; closing it again
//! asks nothing more; opening it asks for the screen back and says so; a
//! compositor that does not answer is asked again on the clock's tick. A
//! brightness key steps the panel and says the level; one the display did
//! not take says so; where no panel takes one nothing is said. Its own
//! binary: the scene and the context are the process's.

use std::sync::Mutex;

use desktop_screen_proofs::desk::paint_seen;
use desktop_screen_proofs::server::handlers::{lid, system_keys};
use desktop_screen_proofs::state::system_key::{system_key, SystemKey};
use desktop_screen_proofs::state::Context;
use nonos_libc::scene::{set, Scene};

const LID: u16 = 0x0013;
const BRIGHTNESS_STEP: u16 = 0x0014;

/// What the compositor was asked: each op and its first word.
static ASKED: Mutex<Vec<(u16, u32)>> = Mutex::new(Vec::new());
/// How it answers: whether at all, a brightness step's status and level.
static ANSWER: Mutex<(bool, i32, u32)> = Mutex::new((true, 0, 60));

fn compositor(name: &str, ask: &[u8]) -> Option<Vec<u8>> {
    if name != "compositor" || ask.len() < 20 {
        return None;
    }
    let op = u16::from_le_bytes([ask[6], ask[7]]);
    if op != LID && op != BRIGHTNESS_STEP {
        return None;
    }
    let word = ask.get(20..24).map_or(0, |w| u32::from_le_bytes(w.try_into().unwrap()));
    ASKED.lock().unwrap().push((op, word));
    let (answers, status, level) = *ANSWER.lock().unwrap();
    if !answers {
        return None;
    }
    let mut reply = ask[..20].to_vec();
    let body: Vec<u8> = if op == BRIGHTNESS_STEP {
        [status.to_le_bytes(), level.to_le_bytes()].concat()
    } else {
        0i32.to_le_bytes().to_vec()
    };
    reply[16..20].copy_from_slice(&(body.len() as u32).to_le_bytes());
    reply.extend_from_slice(&body);
    Some(reply)
}

/// The key code the shell reads as `want`.
fn code(want: SystemKey) -> u32 {
    (0..0x1_0000).find(|&c| system_key(c) == Some(want)).expect("a code for the key")
}

fn asked() -> Vec<(u16, u32)> {
    std::mem::take(&mut *ASKED.lock().unwrap())
}

fn toasts(ctx: &Context) -> Vec<String> {
    let t = ctx.toasts.iter_live().map(|t| String::from_utf8_lossy(&t.text[..t.len]).into_owned());
    t.collect()
}

fn answer(answers: bool, status: i32, level: u32) {
    *ANSWER.lock().unwrap() = (answers, status, level);
}

fn lid_keys(ctx: &mut Context) {
    let (close, open) = (code(SystemKey::Lid(true)), code(SystemKey::Lid(false)));
    assert!(system_keys::key(ctx, close), "a system key");
    assert_eq!(asked(), [(LID, 1)], "the screen asked dark, once");
    let said = toasts(ctx);
    assert!(said.iter().any(|t| t == "Lid closed: screen off, computer still running"), "{said:?}");
    system_keys::key(ctx, close);
    assert_eq!(asked(), [], "closed again: nothing more asked");
    lid::tell(ctx);
    assert_eq!(asked(), [], "the tick asks nothing a compositor has heard");
    answer(false, 0, 0);
    system_keys::key(ctx, open);
    assert_eq!(asked(), [(LID, 0)], "opened: the screen asked back");
    lid::tell(ctx);
    assert_eq!(asked(), [(LID, 0)], "unanswered: asked again on the tick");
    answer(true, 0, 60);
    lid::tell(ctx);
    assert_eq!(asked(), [(LID, 0)], "answered at last");
    lid::tell(ctx);
    assert_eq!(asked(), [], "and then no more");
    let said = toasts(ctx);
    let stayed = said.iter().filter(|t| t.starts_with("Lid closed")).count();
    assert_eq!(stayed, 1, "one notice, replaced, not stacked: {said:?}");
}

fn brightness_keys(ctx: &mut Context) {
    let (up, down) = (code(SystemKey::Brightness(true)), code(SystemKey::Brightness(false)));
    answer(true, 0, 60);
    assert!(system_keys::key(ctx, up));
    assert_eq!(asked(), [(BRIGHTNESS_STEP, 1)], "the panel stepped up");
    assert!(toasts(ctx).iter().any(|t| t == "Brightness 60%"), "{:?}", toasts(ctx));
    answer(true, 0, 5);
    system_keys::key(ctx, down);
    assert_eq!(asked(), [(BRIGHTNESS_STEP, 0)], "and down");
    let said = toasts(ctx);
    assert!(said.iter().any(|t| t == "Brightness 5%"), "{said:?}");
    assert!(!said.iter().any(|t| t == "Brightness 60%"), "replaced, not stacked: {said:?}");
    answer(true, -5, 0);
    system_keys::key(ctx, up);
    assert!(toasts(ctx).iter().any(|t| t == "Brightness did not change"), "{:?}", toasts(ctx));
    answer(false, 0, 0);
    system_keys::key(ctx, up);
    assert!(toasts(ctx).iter().any(|t| t == "Brightness did not change"), "no answer");
    ctx.toasts.clear();
    answer(true, -2, 0);
    system_keys::key(ctx, up);
    assert_eq!(asked().len(), 3, "each key asked");
    assert!(toasts(ctx).iter().all(|t| !t.starts_with("Brightness")), "no panel: nothing said");
}

#[test]
fn the_lid_and_brightness_keys_reach_the_compositor_and_say_what_came_of_it() {
    set(Scene { answer: compositor, ..Scene::default() });
    paint_seen(
        1280,
        800,
        |ctx| {
            ctx.ports.compositor_port = 4007;
            lid_keys(ctx);
            brightness_keys(ctx);
        },
        |_| (),
    );
}
