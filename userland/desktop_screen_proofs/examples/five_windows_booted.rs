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

//! The desktop with five windows open, the shell's share on the host as it
//! is booted: each surface kept as two backings, the compositor taking every
//! frame. The chrome is painted again and shown by the shell's own code the
//! way it repaints after what a person does (server/repaint.rs): a menubar
//! menu opened and closed, focus moved from one window to the next, a window
//! closed and opened again, the whole chrome, and Alt+Tab pressed with ten
//! windows open, as the shell's handler shows it, at 1920x1080 and
//! 3840x2160. Then the most heap the shell took while it painted, past its
//! four backings, which a booted shell has mapped and not on its heap: the
//! frame it keeps off screen, when it keeps one. Run with --release on one
//! core:
//!
//!     cargo run --release --example five_windows_booted
//!
//! One line each:
//!
//!     five windows booted shell menu 3840x2160: mean 1.23 ms, 99th 2.34 ms
//!     five windows booted shell heap past its backings 3840x2160 0.4 MiB

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use std::time::Instant;

use desktop_screen_proofs::desk::paint_seen;
use desktop_screen_proofs::render::band_frame::Apart;
use desktop_screen_proofs::render::menubar_menu;
use desktop_screen_proofs::render::switch::strip_area;
use desktop_screen_proofs::render::ui_font::set_scale;
use desktop_screen_proofs::server::repaint::{
    repaint, repaint_dropdown, repaint_focus, repaint_strip,
};
use desktop_screen_proofs::state::ctx::flip::Flip;
use desktop_screen_proofs::state::{
    track_window_closed, track_window_opened, Context, LAUNCHER_APPS,
};
use nonos_libc::scene::{set, Scene};

struct Counted;
static LIVE: AtomicIsize = AtomicIsize::new(0);
static PEAK: AtomicIsize = AtomicIsize::new(0);

// SAFETY: every block is the system allocator's, passed on unchanged; the
// counts are plain atomics and change no block.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // SAFETY: the layout is the caller's, as alloc asks.
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            let now = LIVE.fetch_add(l.size() as isize, Relaxed) + l.size() as isize;
            PEAK.fetch_max(now, Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size() as isize, Relaxed);
        // SAFETY: the block and its layout are the caller's, from alloc.
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static ALLOC: Counted = Counted;

const WINDOWS: u32 = 5;
/// The uptime of the `demo_screen_proofs` libc shim.
const NOW: i64 = 8_049_000;
/// How many windows are open when Alt+Tab walks them.
const SWITCHED: u32 = 10;
const TIMES: usize = 200;

/// The compositor (pid 7 of the fixed machine, port 4007): every call
/// answered with status 0, so every frame shown is taken.
fn compositor(name: &str, ask: &[u8]) -> Option<Vec<u8>> {
    if name != "compositor" || ask.len() < 20 {
        return None;
    }
    let mut reply = ask[..20].to_vec();
    reply[16..20].copy_from_slice(&4u32.to_le_bytes());
    reply.extend_from_slice(&0i32.to_le_bytes());
    Some(reply)
}

fn open(c: &mut Context, windows: u32) {
    for i in 0..windows {
        let app = i as usize % LAUNCHER_APPS.len().min(c.taskbar.open.len());
        track_window_opened(&mut c.taskbar, 1, 100 + i, app);
        c.switch.focused((100 + i, 1));
    }
}

/// What a person does, the `n`th time, and the repaint the shell makes for it.
fn act(c: &mut Context, what: &str, n: usize) {
    let i = n as u32 % WINDOWS;
    match what {
        "menu" => {
            let was = menubar_menu::reach(c);
            c.menubar.open = if n.is_multiple_of(2) { Some(0) } else { None };
            repaint_dropdown(c, was);
        }
        "focus" => {
            c.switch.focused((100 + i, 1));
            c.taskbar.active = (i as usize % LAUNCHER_APPS.len()) as u8;
            repaint_focus(c);
        }
        "close and open" => {
            let app = i as usize % LAUNCHER_APPS.len().min(c.taskbar.open.len());
            if n.is_multiple_of(2) {
                let _ = track_window_closed(&mut c.taskbar, 100 + i, 1);
            } else {
                track_window_opened(&mut c.taskbar, 1, 100 + i, app);
            }
            repaint_focus(c);
        }
        // Alt+Tab as the shell's handler takes it (server/handlers/
        // switch_key.rs) once the window has taken focus: the run steps on
        // and the strip is shown again.
        "switch" => {
            let was = strip_area(c);
            let _ = c.switch.step(NOW + n as i64, false);
            repaint_strip(c, was);
        }
        _ => repaint(c),
    }
}

/// The shell at `w` by `h` on two backings a surface, its five windows open,
/// doing `what`: the times of each repaint after a first round, and the most
/// heap it took past what it held before its first paint.
fn run(w: u32, h: u32, what: &str) -> (Vec<u64>, isize) {
    let words = (w * h) as usize;
    // Filled, so every page of the four is there before the first paint, as
    // a booted shell's mapped backings are, and none is first touched while
    // a repaint is timed.
    let mut b: Vec<Vec<u32>> = (0..4).map(|_| vec![0xFF00_0000u32; words]).collect();
    let mut t = Vec::with_capacity(TIMES);
    let mut took = 0;
    paint_seen(
        w,
        h,
        |c| {
            let va = |v: &mut Vec<u32>| v.as_mut_ptr() as u64;
            let (d, rest) = b.split_at_mut(2);
            c.desk = Flip { va: [va(&mut d[0]), va(&mut d[1])], handle: [11, 12], shown: 0 };
            c.chrome =
                Flip { va: [va(&mut rest[0]), va(&mut rest[1])], handle: [21, 22], shown: 0 };
            c.apart = Apart::new();
            c.ports.compositor_port = 4007;
            set(Scene { answer: compositor, ..Scene::default() });
            set_scale(c.scale);
            open(c, if what == "switch" { SWITCHED } else { WINDOWS });
            let base = LIVE.load(Relaxed);
            PEAK.store(base, Relaxed);
            for n in 0..2 * TIMES {
                let begun = Instant::now();
                act(c, what, n);
                if n >= TIMES {
                    t.push(begun.elapsed().as_micros() as u64);
                }
            }
            took = PEAK.load(Relaxed) - base;
        },
        |_| (),
    );
    t.sort_unstable();
    (t, took)
}

fn main() {
    for (w, h) in [(1024u32, 768u32), (1920, 1080), (3840, 2160)] {
        let mut most = 0;
        for what in ["menu", "focus", "close and open", "whole", "switch"] {
            let (t, took) = run(w, h, what);
            most = most.max(took);
            let mean = t.iter().sum::<u64>() as f64 / t.len() as f64 / 1000.0;
            let p99 = t[t.len() * 99 / 100] as f64 / 1000.0;
            println!(
                "five windows booted shell {what} {w}x{h}: mean {mean:.2} ms, 99th {p99:.2} ms"
            );
        }
        let mib = most as f64 / (1 << 20) as f64;
        println!("five windows booted shell heap past its backings {w}x{h} {mib:.1} MiB");
    }
}
