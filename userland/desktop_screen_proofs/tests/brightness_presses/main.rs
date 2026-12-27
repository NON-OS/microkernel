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

//! A hundred brightness key presses through the shell's own path, as a held
//! key repeats them, against a compositor of the test's whose panel moves
//! ten points a step between 0 and 100: sixty up, so it sits at the top for
//! fifty of them, then forty down. Each press is one pass of the shell's
//! loop, the key and then the toast layer synced as the loop syncs it
//! (server/runner/run.rs). After each pass the compositor was asked one
//! step, in the key's direction, and nothing else but the toasts' one
//! damage; the one brightness notice says the level that step answered,
//! never an earlier one; the toasts' pixels on screen are those of that
//! level, the same each time it comes back and not those of another; and
//! nothing the shell keeps has grown. The shell is one thread, so a pass is
//! timed on one core, and each is held under a frame at 60 Hz. The hundred are
//! pressed three times over and each press keeps its shortest: what the shell
//! does it does every time, while another program that took the core did so
//! once. Its own binary: the scene and the context are the process's. NONOS_BRIGHTNESS_PRESSES=print
//! prints the times; run under `taskset -c 0` for a core of its own.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use desktop_screen_proofs::desk::paint_seen;
use desktop_screen_proofs::render::sync_toast_layer;
use desktop_screen_proofs::render::toasts::place::toast_rect;
use desktop_screen_proofs::server::handlers::system_keys;
use desktop_screen_proofs::state::system_key::{system_key, SystemKey};
use desktop_screen_proofs::state::Context;
use nonos_libc::scene::{set, Scene};

const DAMAGE_COMMIT: u16 = 0x0003;
const BRIGHTNESS_STEP: u16 = 0x0014;
const W: u32 = 1280;
const H: u32 = 800;
const PRESSES: usize = 100;
const UP: usize = 60;
const ROUNDS: usize = 3;
const START: u32 = 50;
const STEP: u32 = 10;
/// A frame at 60 Hz: no press may hold the shell past the frame it is in.
const FRAME: Duration = Duration::from_micros(16_667);

/// Every op the compositor was asked, with its first word.
static ASKED: Mutex<Vec<(u16, u32)>> = Mutex::new(Vec::new());
/// The panel's level, as the compositor of the test keeps it.
static LEVEL: Mutex<u32> = Mutex::new(START);

fn compositor(name: &str, ask: &[u8]) -> Option<Vec<u8>> {
    if name != "compositor" || ask.len() < 20 {
        return None;
    }
    let op = u16::from_le_bytes([ask[6], ask[7]]);
    let word = ask.get(20..24).map_or(0, |w| u32::from_le_bytes(w.try_into().unwrap()));
    ASKED.lock().unwrap().push((op, word));
    let mut body = 0i32.to_le_bytes().to_vec();
    if op == BRIGHTNESS_STEP {
        let mut level = LEVEL.lock().unwrap();
        *level = if word == 1 { (*level + STEP).min(100) } else { level.saturating_sub(STEP) };
        body.extend_from_slice(&level.to_le_bytes());
    }
    let mut reply = ask[..20].to_vec();
    reply[16..20].copy_from_slice(&(body.len() as u32).to_le_bytes());
    reply.extend_from_slice(&body);
    Some(reply)
}

fn code(want: SystemKey) -> u32 {
    (0..0x1_0000).find(|&c| system_key(c) == Some(want)).expect("a code for the key")
}

fn asked() -> Vec<(u16, u32)> {
    std::mem::take(&mut *ASKED.lock().unwrap())
}

fn notices(ctx: &Context) -> Vec<String> {
    let t = ctx.toasts.iter_live().map(|t| String::from_utf8_lossy(&t.text[..t.len]).into_owned());
    t.filter(|t| t.starts_with("Brightness")).collect()
}

/// What the shell keeps that a press could grow.
fn kept(ctx: &Context) -> (usize, usize) {
    (ctx.toasts.iter_live().count(), ctx.back.capacity())
}

/// The toasts' rectangle as the screen shows it now.
fn toast_pixels(ctx: &Context) -> Vec<u32> {
    let r = toast_rect(ctx.main().0, ctx.main().1);
    let words = (ctx.width * ctx.height) as usize;
    // SAFETY: shown_va is the chrome paint_seen gave the shell, a Vec of
    // width * height words that lives until the closure this runs in ends.
    let px = unsafe { std::slice::from_raw_parts(ctx.chrome.shown_va() as *const u32, words) };
    let mut out = Vec::with_capacity((r.w * r.h) as usize);
    for y in r.y..(r.y + r.h).min(ctx.height) {
        let row = (y * ctx.width) as usize;
        out.extend_from_slice(&px[row + r.x as usize..row + (r.x + r.w).min(ctx.width) as usize]);
    }
    out
}

/// One pass of the loop: the key, then the toasts synced.
fn press(ctx: &mut Context, key: u32) -> Duration {
    let begun = Instant::now();
    system_keys::key(ctx, key);
    if ctx.toast_view.toasts_synced != ctx.toasts.generation() {
        sync_toast_layer(ctx);
    }
    begun.elapsed()
}

fn presses(ctx: &mut Context) -> Vec<Duration> {
    let (up, down) = (code(SystemKey::Brightness(true)), code(SystemKey::Brightness(false)));
    let mut times = Vec::with_capacity(PRESSES);
    let mut seen: HashMap<u32, Vec<u32>> = HashMap::new();
    let mut steady = None;
    *LEVEL.lock().unwrap() = START;
    asked();
    for i in 0..PRESSES {
        let going_up = i < UP;
        let before = *LEVEL.lock().unwrap();
        times.push(press(ctx, if going_up { up } else { down }));
        let level = *LEVEL.lock().unwrap();
        let want = if going_up { (before + STEP).min(100) } else { before.saturating_sub(STEP) };
        assert_eq!(level, want, "{i}: the panel moved one step");
        let ops = asked();
        let steps: Vec<_> = ops.iter().filter(|&&(op, _)| op == BRIGHTNESS_STEP).collect();
        assert_eq!(steps, [&(BRIGHTNESS_STEP, u32::from(going_up))], "{i}: one step: {ops:?}");
        let other = ops.iter().filter(|&&(op, _)| op != BRIGHTNESS_STEP && op != DAMAGE_COMMIT);
        assert_eq!(other.count(), 0, "{i}: nothing else asked: {ops:?}");
        assert_eq!(ctx.toast_view.toasts_drawn, ctx.toasts.generation(), "{i}: drawn this pass");
        assert_eq!(notices(ctx), [format!("Brightness {level}%")], "{i}: the level now, once");
        let px = toast_pixels(ctx);
        match seen.get(&level) {
            Some(was) => assert!(*was == px, "{i}: {level}% drawn as it was the first time"),
            None => {
                for (other, was) in &seen {
                    assert!(*was != px, "{i}: {level}% not drawn as {other}%");
                }
                seen.insert(level, px);
            }
        }
        match (i, steady) {
            (0, _) => steady = Some((ops.len(), kept(ctx))),
            (_, Some(was)) => assert_eq!((ops.len(), kept(ctx)), was, "{i}: as much as the first"),
            _ => unreachable!(),
        }
    }
    assert_eq!(seen.len(), 11, "every level from 0% to 100% was shown");
    times
}

#[test]
fn a_hundred_brightness_presses_each_say_the_level_now_within_a_frame() {
    set(Scene { answer: compositor, ..Scene::default() });
    let mut times = vec![Duration::MAX; PRESSES];
    paint_seen(
        W,
        H,
        |ctx| {
            ctx.ports.compositor_port = 4007;
            for _ in 0..ROUNDS {
                for (least, took) in times.iter_mut().zip(presses(ctx)) {
                    *least = took.min(*least);
                }
            }
        },
        |_| (),
    );
    times.sort_unstable();
    let (p99, most) = (times[PRESSES * 99 / 100 - 1], times[PRESSES - 1]);
    if std::env::var("NONOS_BRIGHTNESS_PRESSES").as_deref() == Ok("print") {
        let mean = times.iter().sum::<Duration>() / PRESSES as u32;
        println!("a press and its frame at {W}x{H}: mean {mean:?}, p99 {p99:?}, most {most:?}");
    }
    assert!(most < FRAME, "a press held the shell {most:?}, past a frame");
}
