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

//! What tabs cost the Terminal, measured on the host: the heap one empty
//! tab holds, and the heap each tab holds once its scrollback is full of
//! the widest lines a screen shows, a line that wraps keeping the screen's
//! whole width. Its own binary: the allocator that counts is the process's.
//! NONOS_TABS_COST=print prints the numbers.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::{
    App, InputEvent, InputKind, PaintBuffer, KEY_BACKSPACE, KEY_ENTER, KEY_UP, MOD_CTRL, MOD_SHIFT,
};
use nonos_libc::show;

struct Counting;

static NOW: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is passed to System unchanged; only the counts are kept.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // SAFETY: as System::alloc, with the caller's layout.
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            let now = NOW.fetch_add(l.size(), Relaxed) + l.size();
            PEAK.fetch_max(now, Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        NOW.fetch_sub(l.size(), Relaxed);
        // SAFETY: as System::dealloc, on what System gave.
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// The widest screen the Terminal opens on, at the smallest text, so a
/// wrapped line keeps the most cells.
const W: u32 = 1920;
const H: u32 = 1080;
/// The heap the Terminal starts with (capsule_terminal main.rs).
const HEAP: usize = 64 << 20;
/// Runs of the wide line in each tab: enough to fill a 3000-row scrollback.
const RUNS: usize = 500;
const KEY_T: u32 = 0x54;
const ZOOM_OUT: u32 = 0x2D;

fn key(code: u32, flags: u16) -> InputEvent {
    InputEvent {
        kind: InputKind::KeyDown,
        flags,
        code,
        x: 0,
        y: 0,
        delta_x: 0,
        delta_y: 0,
        timestamp_ns: 0,
    }
}

fn press(term: &mut Terminal, code: u32, flags: u16) {
    term.on_event(key(code, flags));
    let _ = term.on_tick();
}

fn paint(term: &mut Terminal, px: &mut [u32]) {
    let mut fb = PaintBuffer { pixels: px, stride_words: W, width: W, height: H };
    term.paint(&mut fb);
}

/// Fill the tab in front: one wide line, then Up and Enter until its
/// scrollback is full.
fn fill(term: &mut Terminal) {
    let wide = format!("echo {}", "0123456789".repeat(95));
    wide.bytes().for_each(|b| _ = term.on_event(key(u32::from(b), 0)));
    press(term, KEY_ENTER, 0);
    for _ in 0..RUNS {
        press(term, KEY_UP, 0);
        press(term, KEY_ENTER, 0);
    }
}

#[derive(Debug)]
struct Cost {
    tabs: usize,
    empty_tab: usize,
    full_tab: usize,
    all: usize,
    peak: usize,
}

fn measured() -> Cost {
    show(W, H, "driver.virtio_gpu0");
    let mut px = vec![0u32; (W * H) as usize];
    let base = NOW.load(Relaxed);
    PEAK.store(base, Relaxed);
    let mut term = Terminal::new();
    term.on_event(key(u32::from(b'x'), 0));
    term.on_event(key(KEY_BACKSPACE, 0));
    (0..6).for_each(|_| press(&mut term, ZOOM_OUT, MOD_CTRL));
    paint(&mut term, &mut px);
    let one = NOW.load(Relaxed);
    press(&mut term, KEY_T, MOD_CTRL | MOD_SHIFT);
    paint(&mut term, &mut px);
    let empty_tab = NOW.load(Relaxed) - one;
    // Every tab the Terminal opens, each filled.
    let mut tabs = 2;
    loop {
        let before = NOW.load(Relaxed);
        press(&mut term, KEY_T, MOD_CTRL | MOD_SHIFT);
        paint(&mut term, &mut px);
        if NOW.load(Relaxed) == before {
            break;
        }
        tabs += 1;
        if tabs == 64 {
            break;
        }
    }
    let filled = NOW.load(Relaxed);
    fill(&mut term);
    paint(&mut term, &mut px);
    let full_tab = NOW.load(Relaxed) - filled + empty_tab;
    for _ in 1..tabs {
        press(&mut term, 0x09, MOD_CTRL);
        press(&mut term, nonos_app_skeleton::KEY_PAGE_UP, MOD_CTRL);
        fill(&mut term);
    }
    paint(&mut term, &mut px);
    let all = NOW.load(Relaxed) - base;
    Cost { tabs, empty_tab, full_tab, all, peak: PEAK.load(Relaxed) - base }
}

#[test]
fn every_tab_full_fits_the_terminal_s_heap() {
    let cost = measured();
    if std::env::var("NONOS_TABS_COST").as_deref() == Ok("print") {
        std::println!("{cost:?}");
        std::println!(
            "per full tab {} KiB; {} tabs {} KiB; heap {} KiB",
            cost.full_tab >> 10,
            cost.tabs,
            cost.all >> 10,
            HEAP >> 10
        );
    }
    // Each tab kept 3000 rows of whatever it was shown: 19.7 MB a tab of
    // these, nine tabs 178 MB against a 64 MB heap. Now a tab's history
    // holds 1.5 MB at most, and twenty full tabs fit with room to spare.
    assert_eq!(cost.tabs, 20, "twenty tabs open");
    assert!(cost.empty_tab < cost.full_tab, "{cost:?}");
    assert!(cost.full_tab < 3 << 20, "a full tab holds {} bytes", cost.full_tab);
    assert!(
        cost.all <= cost.peak && cost.peak < HEAP / 8 * 7,
        "twenty full tabs hold {} bytes",
        cost.peak
    );
}
