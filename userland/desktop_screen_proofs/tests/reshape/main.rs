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

//! A display pulled out or plugged in while the desktop is up: the
//! compositor's canvas changes size and the shell moves its desk and chrome
//! onto four backings of the new size (server/reshape.rs). The frame the
//! compositor is then shown, the next repaint, and the frame flipped in on
//! the second backing once the menu closes are held pixel for pixel to a
//! desktop started fresh at the new size in the same state: icons on the
//! desk, toasts up, and the desk's right-click menu opened near the right
//! edge of the wider canvas, which must come back on screen. Then back to
//! the first size. The compositor's side is played by a ledger: the bands
//! each backing is placed in, and the old handles given back and their
//! memory unmapped only once the new ones are in. A register refused at any
//! of the four steps leaves the context, the old frames and the old handles
//! as they were, the old surfaces put back in the bands the new may have
//! taken. Its own binary: the scale and the Text size are the process's.
//! SETUP_GOLDEN=update refreshes the frames.

// The frames here are of the desktop with no dock (Cargo.toml).
#![cfg(not(feature = "desktop-dock"))]

#[path = "../../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
#[path = "../../../setup_screen_proofs/tests/screens/golden.rs"]
mod golden;
#[path = "../../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
#[path = "../../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;

use desktop_screen_proofs::desk::paint_seen;
use desktop_screen_proofs::render::band_frame::Apart;
use desktop_screen_proofs::render::desktop_menu;
use desktop_screen_proofs::render::ui_font::set_scale;
use desktop_screen_proofs::server::repaint::repaint;
use desktop_screen_proofs::server::reshape::{reshape, Overlay, Surfaces};
use desktop_screen_proofs::state::canvas_follow::{CanvasFollow, WAIT_TICKS};
use desktop_screen_proofs::state::ctx::flip::Flip;
use desktop_screen_proofs::state::toast::UptimeMs;
use desktop_screen_proofs::state::trusted_rule::{CHROME_Z, TRUSTED_Z};
use desktop_screen_proofs::state::{Context, NotifyLevel};
use desktop_screen_proofs::vfs_client::Entry;
use nonos_libc::scene::{set, Scene};

use golden::check;
use shot::Shot;

/// One test at a time: the scale, the Text size and the shim's compositor
/// are the process's.
static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn one() -> std::sync::MutexGuard<'static, ()> {
    ONE.lock().unwrap_or_else(|e| e.into_inner())
}

/// The uptime of the `demo_screen_proofs` libc shim.
const NOW: i64 = 8_049_000;
const DESK_Z: u32 = 1;

/// The compositor (port 4007 of the shim's fixed machine): every call taken.
fn compositor(name: &str, ask: &[u8]) -> Option<Vec<u8>> {
    if name != "compositor" || ask.len() < 20 {
        return None;
    }
    let mut reply = ask[..20].to_vec();
    reply[16..20].copy_from_slice(&4u32.to_le_bytes());
    reply.extend_from_slice(&0i32.to_le_bytes());
    Some(reply)
}

/// Two backings of a `w` by `h` canvas, as overlays the shell's own setup
/// would map.
struct Pair {
    px: [Vec<u32>; 2],
}

impl Pair {
    fn new(w: u32, h: u32) -> Self {
        Pair { px: [vec![0; (w * h) as usize], vec![0; (w * h) as usize]] }
    }

    fn overlays(&mut self, w: u32, h: u32) -> [Overlay; 2] {
        self.px.each_mut().map(|p| Overlay {
            width: w,
            height: h,
            stride: w * 4,
            byte_len: u64::from(w * h * 4),
            backing_va: p.as_mut_ptr() as u64,
        })
    }
}

fn read(va: u64, words: usize) -> Vec<u32> {
    // SAFETY: every va read here is one of the test's own backings of
    // `words` pixels, which nothing writes while it is copied out.
    unsafe { core::slice::from_raw_parts(va as *const u32, words) }.to_vec()
}

/// What the compositor and the memory system were asked, in order.
#[derive(Default)]
struct Ledger {
    next: u64,
    refuse_at: Option<usize>,
    registered: Vec<(u64, u64, u32)>,
    placed: Vec<(u64, u32)>,
    released: Vec<u64>,
    unmapped: Vec<(u64, u64)>,
}

impl Surfaces for Ledger {
    fn register(&mut self, _: &mut Context, o: &Overlay, z: u32) -> Result<u64, &'static str> {
        if self.refuse_at == Some(self.registered.len()) {
            return Err("overlay surface register rejected");
        }
        self.next += 1;
        self.registered.push((self.next, o.backing_va, z));
        Ok(self.next)
    }

    fn place(&mut self, _: &mut Context, handle: u64, z: u32) -> Result<(), &'static str> {
        self.placed.push((handle, z));
        Ok(())
    }

    fn release(&mut self, handle: u64) {
        assert!(!self.released.contains(&handle), "handle {handle} given back twice");
        self.released.push(handle);
    }

    fn unmap(&mut self, va: u64, byte_len: u64) {
        self.unmapped.push((va, byte_len));
    }
}

/// The state the desktop is in when the display goes: the same on the
/// reshaped desktop and on the fresh one.
fn state(c: &mut Context, wide: u32) {
    set_scale(c.scale);
    c.desktop_items = ["Notes", "Pictures", "budget.ods", "Screenshots", "plan.txt"]
        .iter()
        .map(|n| Entry { name: (*n).into(), is_dir: !n.contains('.'), children: 2 })
        .collect();
    for (i, (text, level)) in [
        (&b"Display connected"[..], NotifyLevel::Info),
        (&b"Files: the copy stopped"[..], NotifyLevel::Error),
    ]
    .into_iter()
    .enumerate()
    {
        c.toasts.push(text, level, UptimeMs(NOW - 1000 + 1000 * i as i64));
    }
    c.desk_ui.desktop_menu = Some((wide - 60, 400));
}

/// The desktop drawn fresh at `w` by `h` in the same state: desk and chrome.
fn fresh(w: u32, h: u32, wide: u32) -> (Vec<u32>, Vec<u32>) {
    let (d, ()) = paint_seen(w, h, |c| state(c, wide), |_| ());
    (d.desk, d.chrome)
}

/// The booted shell at `w` by `h` on `old`, its first frame shown.
fn booted(c: &mut Context, old: &mut [Pair; 2], wide: u32) {
    let (w, h) = (c.width, c.height);
    let [d, ch] = old;
    let [d0, d1] = d.overlays(w, h);
    let [c0, c1] = ch.overlays(w, h);
    c.desk = Flip { va: [d0.backing_va, d1.backing_va], handle: [11, 12], shown: 0 };
    c.chrome = Flip { va: [c0.backing_va, c1.backing_va], handle: [21, 22], shown: 0 };
    c.apart = Apart::new();
    c.ports.compositor_port = 4007;
    set(Scene { answer: compositor, ..Scene::default() });
    state(c, wide);
    repaint(c);
}

fn shown(c: &Context) -> (Vec<u32>, Vec<u32>) {
    let words = (c.stride / 4 * c.height) as usize;
    (read(c.desk.shown_va(), words), read(c.chrome.shown_va(), words))
}

fn over(top: u32, under: u32) -> u32 {
    let a = top >> 24;
    let mix = |s: u32| (((top >> s) & 0xFF) * a + ((under >> s) & 0xFF) * (255 - a)) / 255;
    0xFF00_0000 | mix(16) << 16 | mix(8) << 8 | mix(0)
}

fn same(at: &str, (desk, chrome): &(Vec<u32>, Vec<u32>), want: &(Vec<u32>, Vec<u32>)) {
    let w = (desk.len() / 1080).max(1);
    let off = |a: &[u32], b: &[u32]| {
        let d: Vec<usize> =
            a.iter().zip(b).enumerate().filter(|(_, (x, y))| x != y).map(|(i, _)| i).collect();
        let xs = d.iter().map(|i| i % w);
        let ys = d.iter().map(|i| i / w);
        format!(
            "{} in x {:?}..{:?} y {:?}..{:?}",
            d.len(),
            xs.clone().min(),
            xs.max(),
            ys.clone().min(),
            ys.max()
        )
    };
    assert_eq!(desk.len(), want.0.len(), "{at}: the desk is the canvas's size");
    assert!(*desk == want.0, "{at}: the desk is {} pixels off a fresh one", off(desk, &want.0));
    assert!(
        *chrome == want.1,
        "{at}: the chrome is {} pixels off a fresh one",
        off(chrome, &want.1)
    );
}

/// From `from` to `to` and back, the ledger checked at each move.
fn follow(from: (u32, u32), to: (u32, u32), golden: Option<&str>) {
    let wide = from.0.max(to.0);
    let mut old = [Pair::new(from.0, from.1), Pair::new(from.0, from.1)];
    let mut new = [Pair::new(to.0, to.1), Pair::new(to.0, to.1)];
    let mut back = [Pair::new(from.0, from.1), Pair::new(from.0, from.1)];
    let want_to = fresh(to.0, to.1, wide);
    let want_from = fresh(from.0, from.1, wide);
    let (d, ()) = paint_seen(
        to.0,
        to.1,
        |c| {
            state(c, wide);
            c.desk_ui.desktop_menu = None;
        },
        |_| (),
    );
    let want_shut = (d.desk, d.chrome);
    paint_seen(
        from.0,
        from.1,
        |c| {
            booted(c, &mut old, wide);
            let at = format!("{}x{} -> {}x{}", from.0, from.1, to.0, to.1);
            same(&format!("{at}, before"), &shown(c), &want_from);
            let old_va = [c.desk.va, c.chrome.va];
            let old_len = u64::from(from.0 * 4 * from.1);
            let (desk, chrome) = (new[0].overlays(to.0, to.1), new[1].overlays(to.0, to.1));
            let mut l = Ledger::default();
            assert_eq!(reshape(c, [&desk, &chrome], &mut l), Ok(()), "{at}");
            assert_eq!((c.width, c.height, c.stride), (to.0, to.1, to.0 * 4), "{at}");
            let z: Vec<u32> = l.registered.iter().map(|r| r.2).collect();
            assert_eq!(z, [DESK_Z, DESK_Z, CHROME_Z, CHROME_Z], "{at}: the bands, desk first");
            let va: Vec<u64> = l.registered.iter().map(|r| r.1).collect();
            let painted = [desk[1].backing_va, desk[0].backing_va];
            assert_eq!(va[..2], painted, "{at}: the painted desk backing placed last");
            assert_eq!(l.released, [11, 12, 21, 22], "{at}: the old handles, once each");
            let gone: Vec<(u64, u64)> = old_va.iter().flatten().map(|&va| (va, old_len)).collect();
            assert_eq!(l.unmapped, gone, "{at}: the old backings, once each");
            assert!(l.placed.is_empty(), "{at}: nothing put back");
            same(&format!("{at}, as shown"), &shown(c), &want_to);
            let menu = desktop_menu::frame(c).expect("the desk menu stays open");
            assert!(menu.x + menu.w <= to.0 && menu.y + menu.h <= to.1, "{at}: the menu {menu:?}");
            // The runner's next repaint, flipped onto the second backing.
            repaint(c);
            same(&format!("{at}, the next repaint"), &shown(c), &want_to);
            if let Some(name) = golden {
                let (d, ch) = shown(c);
                let px = ch.iter().zip(&d).map(|(&t, &u)| over(t, over(u, 0))).collect();
                check(name, &Shot { w: to.0, h: to.1, px });
            }
            // The menu closed: a frame drawn on the second backing, flipped in.
            c.desk_ui.desktop_menu = None;
            repaint(c);
            assert_eq!(c.chrome.shown, 1, "{at}: the next frame flipped in");
            same(&format!("{at}, the menu closed"), &shown(c), &want_shut);
            c.desk_ui.desktop_menu = Some((wide - 60, 400));
            // And back: the display plugged in again, or pulled out.
            let (desk, chrome) =
                (back[0].overlays(from.0, from.1), back[1].overlays(from.0, from.1));
            let mut l = Ledger { next: 100, ..Ledger::default() };
            assert_eq!(reshape(c, [&desk, &chrome], &mut l), Ok(()), "{at} and back");
            assert_eq!(l.released, [2, 1, 4, 3], "{at} and back: the handles it had");
            same(&format!("{at} and back"), &shown(c), &want_from);
            repaint(c);
            same(&format!("{at} and back, the next repaint"), &shown(c), &want_from);
        },
        |_| (),
    );
}

#[test]
fn the_desktop_follows_a_display_pulled_out_and_plugged_in() {
    let _one = one();
    follow((3840, 1080), (1920, 1080), Some("desktop_25_display_pulled_out"));
    follow((1920, 1080), (3840, 1080), Some("desktop_26_display_plugged_in"));
    follow((1920, 1080), (1024, 768), None);
    follow((1920, 2160), (1920, 1080), None);
}

#[test]
fn a_refused_register_keeps_the_desktop_as_it_was() {
    let _one = one();
    let (from, to) = ((3840u32, 1080u32), (1920u32, 1080u32));
    for refuse_at in 0..4 {
        let mut old = [Pair::new(from.0, from.1), Pair::new(from.0, from.1)];
        let mut new = [Pair::new(to.0, to.1), Pair::new(to.0, to.1)];
        paint_seen(
            from.0,
            from.1,
            |c| {
                booted(c, &mut old, from.0);
                let at = format!("refused at register {refuse_at}");
                let (desk_was, chrome_was) = (c.desk.shown_handle(), c.chrome.shown_handle());
                let before = (c.width, c.height, c.stride, c.scale, c.desk, c.chrome);
                let frames = shown(c);
                let (desk, chrome) = (new[0].overlays(to.0, to.1), new[1].overlays(to.0, to.1));
                let mut l = Ledger { refuse_at: Some(refuse_at), ..Ledger::default() };
                assert!(reshape(c, [&desk, &chrome], &mut l).is_err(), "{at}");
                let after = (c.width, c.height, c.stride, c.scale, c.desk, c.chrome);
                assert_eq!(after, before, "{at}: the context as it was");
                assert!(shown(c) == frames, "{at}: the old frames kept");
                let had: Vec<u64> = l.registered.iter().map(|r| r.0).collect();
                assert_eq!(l.released, had, "{at}: only the new handles given back");
                assert!(l.unmapped.is_empty(), "{at}: no old backing unmapped");
                let mut put = Vec::new();
                if refuse_at >= 1 {
                    put.push((desk_was, DESK_Z));
                }
                if refuse_at >= 3 {
                    put.push((chrome_was, CHROME_Z));
                }
                assert_eq!(l.placed, put, "{at}: the old surfaces back in their bands");
                // Still the shell it was: the next repaint draws the old size.
                repaint(c);
                same(&format!("{at}, the next repaint"), &shown(c), &fresh(from.0, from.1, from.0));
            },
            |_| (),
        );
    }
}

#[test]
fn the_chrome_stays_in_the_trusted_band_while_a_prompt_is_up() {
    let _one = one();
    let (from, to) = ((1920u32, 1080u32), (1024u32, 768u32));
    let mut old = [Pair::new(from.0, from.1), Pair::new(from.0, from.1)];
    let mut new = [Pair::new(to.0, to.1), Pair::new(to.0, to.1)];
    paint_seen(
        from.0,
        from.1,
        |c| {
            booted(c, &mut old, from.0);
            c.trusted.band.up = true;
            let (desk_was, chrome_was) = (c.desk.shown_handle(), c.chrome.shown_handle());
            let (desk, chrome) = (new[0].overlays(to.0, to.1), new[1].overlays(to.0, to.1));
            let mut l = Ledger { refuse_at: Some(3), ..Ledger::default() };
            assert!(reshape(c, [&desk, &chrome], &mut l).is_err());
            assert_eq!(l.registered[2].2, TRUSTED_Z, "the new chrome placed in the band");
            assert_eq!(
                l.placed,
                [(desk_was, DESK_Z), (chrome_was, TRUSTED_Z)],
                "the old put back there"
            );
            let mut l = Ledger::default();
            assert_eq!(reshape(c, [&desk, &chrome], &mut l), Ok(()));
            let z: Vec<u32> = l.registered.iter().map(|r| r.2).collect();
            assert_eq!(z, [DESK_Z, DESK_Z, TRUSTED_Z, TRUSTED_Z]);
        },
        |_| (),
    );
}

#[test]
fn a_size_refused_is_said_once_and_tried_again_after_a_wait() {
    let (shown, canvas) = ((3840, 1080, 15360), (1920, 1080, 7680));
    let mut f = CanvasFollow::default();
    assert!(!f.due(shown, shown), "the same size is not followed");
    assert!(!f.due(shown, (0, 0, 0)), "an empty canvas is not followed");
    assert!(f.due(shown, canvas), "a new size is followed at once");
    assert!(f.refused(canvas), "a first refusal is said");
    for t in 0..WAIT_TICKS {
        assert!(!f.due(shown, canvas), "tick {t} waits");
    }
    assert!(f.due(shown, canvas), "tried again after the wait");
    assert!(!f.refused(canvas), "the same size refused again is not said again");
    let other = (2560, 1440, 10240);
    assert!(f.due(shown, other), "another size is tried at once");
    assert!(f.refused(other), "and its refusal said");
    f.followed();
    assert!(f.due(shown, other), "followed clears the wait");
    assert!(!f.due(other, other));
    assert!(f.due(other, canvas) && f.refused(canvas), "a size back after a follow is news");
}
