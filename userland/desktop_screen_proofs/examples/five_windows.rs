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

//! The desktop with five windows open, the shell's share on the host: its
//! chrome painted again and shown by its own code, the way it repaints after
//! what a person does among the windows (server/repaint.rs): a menubar menu
//! opened and closed, focus moved from one window to the next, a window
//! closed and opened again, and the whole chrome, at 1920x1080 and 3840x2160,
//! and the most heap the program held, the shell's two full-screen buffers
//! with it. Run with --release on one core:
//!
//!     cargo run --release --example five_windows
//!
//! One line each:
//!
//!     five windows shell menu 1920x1080: mean 1.23 ms, 99th 2.34 ms
//!     five windows shell heap peak 98.7 MiB

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use std::time::Instant;

use demo_screen_proofs::desk::paint_seen;
use demo_screen_proofs::render::menubar_menu;
use demo_screen_proofs::render::ui_font::set_scale;
use demo_screen_proofs::server::repaint::{repaint, repaint_dropdown, repaint_focus};
use demo_screen_proofs::state::{track_window_closed, track_window_opened, Context, LAUNCHER_APPS};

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
const TIMES: usize = 200;

fn open(c: &mut Context) {
    for i in 0..WINDOWS {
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
        _ => repaint(c),
    }
}

fn times(c: &mut Context, what: &str) -> Vec<u64> {
    set_scale(c.scale);
    let mut t = Vec::with_capacity(TIMES);
    for n in 0..2 * TIMES {
        let begun = Instant::now();
        act(c, what, n);
        if n >= TIMES {
            t.push(begun.elapsed().as_micros() as u64);
        }
    }
    t.sort_unstable();
    t
}

fn main() {
    for (w, h) in [(1920u32, 1080u32), (3840, 2160)] {
        for what in ["menu", "focus", "close and open", "whole"] {
            let mut t = Vec::new();
            paint_seen(w, h, open, |_| ());
            let _ = paint_seen(
                w,
                h,
                |c| {
                    open(c);
                    t = times(c, what);
                },
                |_| (),
            );
            let mean = t.iter().sum::<u64>() as f64 / t.len() as f64 / 1000.0;
            let p99 = t[t.len() * 99 / 100] as f64 / 1000.0;
            println!("five windows shell {what} {w}x{h}: mean {mean:.2} ms, 99th {p99:.2} ms");
        }
    }
    println!(
        "five windows shell heap peak {:.1} MiB",
        PEAK.load(Relaxed) as f64 / (1 << 20) as f64
    );
}
