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

//! The lid closed and opened fifty times through the shell's own key path,
//! with a passphrase set and no policy store (so Lock when the lid closes
//! reads as on, its default), against a compositor of the test's that keeps
//! every op it is asked. Each close locks the screen before the compositor
//! is asked for it dark; each open asks for it back; the person unlocks in
//! between. No cycle asks more of the compositor than the first, the
//! notices stay one, nothing the shell keeps grows, and the brightness is
//! never touched, so it is as it was. NONOS has no sleep: the machine runs
//! on through every close. Its own binary: the scene and the context are
//! the process's.

use std::sync::Mutex;

use desktop_screen_proofs::desk::paint_seen;
use desktop_screen_proofs::server::handlers::system_keys;
use desktop_screen_proofs::state::lock::LockScreen;
use desktop_screen_proofs::state::system_key::{system_key, SystemKey};
use desktop_screen_proofs::state::Context;
use nonos_libc::scene::{set, Scene};

const LID: u16 = 0x0013;
const BRIGHTNESS_STEP: u16 = 0x0014;
const SET_VCP: u16 = 0x0015;
const OUTPUT_RECTS: u16 = 0x0021;

/// Every op the compositor was asked, with its first word.
static ASKED: Mutex<Vec<(u16, u32)>> = Mutex::new(Vec::new());

fn compositor(name: &str, ask: &[u8]) -> Option<Vec<u8>> {
    if name != "compositor" || ask.len() < 20 {
        return None;
    }
    let op = u16::from_le_bytes([ask[6], ask[7]]);
    let word = ask.get(20..24).map_or(0, |w| u32::from_le_bytes(w.try_into().unwrap()));
    ASKED.lock().unwrap().push((op, word));
    let mut reply = ask[..20].to_vec();
    reply[16..20].copy_from_slice(&4u32.to_le_bytes());
    reply.extend_from_slice(&0i32.to_le_bytes());
    Some(reply)
}

fn code(want: SystemKey) -> u32 {
    (0..0x1_0000).find(|&c| system_key(c) == Some(want)).expect("a code for the key")
}

fn asked() -> Vec<(u16, u32)> {
    std::mem::take(&mut *ASKED.lock().unwrap())
}

/// What the shell keeps that a cycle could grow.
fn kept(ctx: &Context) -> (usize, usize, usize, usize) {
    let toasts = ctx.toasts.iter_live().count();
    (toasts, ctx.lock.outputs.len(), ctx.lock.outputs.capacity(), ctx.back.capacity())
}

fn cycles(ctx: &mut Context) {
    let (close, open) = (code(SystemKey::Lid(true)), code(SystemKey::Lid(false)));
    ctx.lock.verifier.took(b"a verifier the keyring handed back");
    assert!(ctx.lock.offered(), "a passphrase is set");
    let mut first: Option<(usize, (usize, usize, usize, usize))> = None;
    let mut steady = None;
    for i in 0..50 {
        asked();
        assert!(!ctx.lock.screen.covers(), "{i}: open and unlocked before the close");
        system_keys::key(ctx, close);
        assert!(ctx.lock.screen.covers(), "{i}: locked by the close");
        let closing = asked();
        let dark = closing.iter().position(|&a| a == (LID, 1)).expect("the screen asked dark");
        let rects = closing.iter().position(|&(op, _)| op == OUTPUT_RECTS).expect("locked");
        assert!(rects < dark, "{i}: the lock is up before the screen goes dark: {closing:?}");
        assert_eq!(closing.iter().filter(|&&a| a == (LID, 1)).count(), 1, "{i}: dark once");
        system_keys::key(ctx, open);
        assert!(ctx.lock.screen.covers(), "{i}: opened on the lock screen");
        let opening = asked();
        assert_eq!(opening.iter().filter(|&&a| a == (LID, 0)).count(), 1, "{i}: back once");
        let all: Vec<_> = closing.iter().chain(&opening).collect();
        let lit = all.iter().filter(|&&&(op, _)| op == BRIGHTNESS_STEP || op == SET_VCP);
        assert_eq!(lit.count(), 0, "{i}: the brightness is never touched");
        // The person unlocks.
        ctx.lock.screen = LockScreen::default();
        // The first lock draws its screen and commits it; each later one
        // finds the frame the same and commits nothing more.
        let now = (all.len(), kept(ctx));
        match (i, first, steady) {
            (0, _, _) => first = Some(now),
            (1, Some(f), _) => {
                assert!(now.0 <= f.0 && now.1 == f.1, "{i}: no more than the first: {all:?}");
                steady = Some(now);
            }
            (_, _, Some(was)) => assert_eq!(now, was, "{i}: as much asked and kept as the second"),
            _ => unreachable!(),
        }
    }
    let notices: Vec<_> = ctx
        .toasts
        .iter_live()
        .map(|t| String::from_utf8_lossy(&t.text[..t.len]).into_owned())
        .filter(|t| t.starts_with("Lid closed"))
        .collect();
    assert_eq!(notices.len(), 1, "one notice, replaced each time: {notices:?}");
}

#[test]
fn fifty_lid_closes_lock_first_grow_nothing_and_leave_the_brightness() {
    set(Scene { answer: compositor, ..Scene::default() });
    paint_seen(
        1280,
        800,
        |ctx| {
            ctx.ports.compositor_port = 4007;
            cycles(ctx);
        },
        |_| (),
    );
}

/// The compositor's side of the lid darkens and redraws: it names no
/// brightness and no panel setting, so nothing it does on a close can leave
/// the backlight changed.
#[test]
fn the_compositor_lid_touches_no_brightness() {
    const LID_RS: &str = include_str!("../../../compositor/src/server/handlers/lid.rs");
    let body = &LID_RS[LID_RS.find("pub fn handle(").expect("the handler")..];
    for word in ["brightness", "Brightness", "vcp", "VCP", "backlight"] {
        assert!(!body.contains(word), "{word}");
    }
}
