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

//! Twenty tabs each running a flood, in the Terminal on one core with its
//! 64 MB heap (a 256 MB machine), measured on the host: every tab's flood goes on whether or
//! not it is in front, no key or tick holds the Terminal past HELD_MAX
//! while they run, each tab's history stays inside its 1.5 MB, and closing
//! a tab gives back all it held. Its own binary: the allocator that counts
//! is the process's. NONOS_TABS_FLOOD=print prints the numbers.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};

use demo_screen_proofs::tab_probe::each_tab;
use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::{
    App, InputEvent, InputKind, PaintBuffer, KEY_BACKSPACE, KEY_ENTER, MOD_CTRL, MOD_SHIFT,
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

/// The screen tests/terminal_flood times one flood on, so the two compare.
const W: u32 = 1024;
const H: u32 = 768;
/// The Terminal's heap (capsule_terminal main.rs), on a 256 MB machine.
const HEAP: usize = 64 << 20;
/// A tab's history and link targets at most (dimensions.rs), and the
/// slack of the one line the bound always keeps.
const TAB_MAX: usize = (1536 << 10) + (8 << 10);
const TABS: usize = 20;
const FLOOD: &str = "seq 1 1000000";
const ALONE: &str = "seq 1 10000000";
/// Ticks the floods are given: at 30 ms a tick, 27 seconds.
const TICKS: usize = 900;
/// Every this many ticks the next tab comes to the front.
const SWITCH: usize = 45;
/// The longest one key, with its frame, may hold the Terminal, as
/// tests/terminal_flood holds one flood to. A tick is held to what a tick
/// of one tab flooding alone takes, timed in the same run: what any tick
/// takes on a host is as loaded as the host is.
const HELD_MAX: Duration = Duration::from_millis(100);
const KEY_T: u32 = 0x54;
const KEY_W: u32 = 0x57;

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

fn paint(term: &mut Terminal, px: &mut [u32]) {
    let mut fb = PaintBuffer { pixels: px, stride_words: W, width: W, height: H };
    term.paint(&mut fb);
}

/// A key or a tick, then the frame; how long the Terminal was held.
fn timed(term: &mut Terminal, px: &mut [u32], event: Option<InputEvent>) -> Duration {
    let t0 = Instant::now();
    match event {
        Some(e) => _ = term.on_event(e),
        None => _ = term.on_tick(),
    }
    paint(term, px);
    t0.elapsed()
}

#[derive(Debug, Default)]
struct Run {
    /// The longest a key held the Terminal, and the hold ninety-nine ticks
    /// in a hundred stay under: with twenty tabs flooding, and with one.
    key_held: Duration,
    p99: Duration,
    p99_alone: Duration,
    /// Writes each tab was fed while the floods ran, the fewest of them, and
    /// the most tabs whose output moved in one tick.
    fewest_writes: u64,
    most_moved: usize,
    /// The most one tab's history held, and the heap at its peak.
    most_tab: usize,
    peak: usize,
    /// The heap with one tab open, with twenty flooded, and after nineteen
    /// were closed, over what it held before the Terminal opened.
    one: usize,
    all: usize,
    closed: usize,
    /// What the tab left open holds in its history.
    left: usize,
}

fn run() -> Run {
    show(W, H, "driver.virtio_gpu0");
    let mut px = vec![0u32; (W * H) as usize];
    let base = NOW.load(Relaxed);
    PEAK.store(base, Relaxed);
    let mut r = Run::default();
    let mut term = Terminal::new();
    term.on_event(key(u32::from(b'x'), 0));
    term.on_event(key(KEY_BACKSPACE, 0));
    paint(&mut term, &mut px);
    r.one = NOW.load(Relaxed) - base;
    // Each tab opened and its flood started, the tab before it left
    // flooding behind.
    for t in 0..TABS {
        if t > 0 {
            term.on_event(key(KEY_T, MOD_CTRL | MOD_SHIFT));
        }
        FLOOD.bytes().for_each(|b| _ = term.on_event(key(u32::from(b), 0)));
        r.key_held = r.key_held.max(timed(&mut term, &mut px, Some(key(KEY_ENTER, 0))));
    }
    assert_eq!(each_tab(&term).len(), TABS, "twenty tabs open");
    let started: Vec<u64> = each_tab(&term).iter().map(|t| t.0).collect();
    let mut ticks = Vec::with_capacity(TICKS);
    let mut solo_px = vec![0u32; (W * H) as usize];
    let mut solo = alone(&mut solo_px);
    let mut solo_ticks = Vec::with_capacity(TICKS);
    for tick in 1..=TICKS {
        let before: Vec<u64> = each_tab(&term).iter().map(|t| t.0).collect();
        ticks.push(timed(&mut term, &mut px, None));
        solo_ticks.push(timed(&mut solo, &mut solo_px, None));
        let moved = each_tab(&term).iter().zip(&before).filter(|(t, b)| t.0 != **b).count();
        r.most_moved = r.most_moved.max(moved);
        if tick % SWITCH == 0 {
            let k = timed(&mut term, &mut px, Some(key(0x09, MOD_CTRL)));
            r.key_held = r.key_held.max(k);
        }
    }
    r.p99 = p99(ticks);
    r.p99_alone = p99(solo_ticks);
    drop((solo, solo_px));
    let tabs = each_tab(&term);
    r.fewest_writes = tabs.iter().zip(&started).map(|(t, s)| t.0 - s).min().expect("tabs");
    r.most_tab = tabs.iter().map(|t| t.1).max().expect("tabs");
    r.all = NOW.load(Relaxed) - base;
    // Nineteen closed, each with the flood it still runs.
    for _ in 1..TABS {
        term.on_event(key(KEY_W, MOD_CTRL | MOD_SHIFT));
        let _ = term.on_tick();
    }
    paint(&mut term, &mut px);
    let tabs = each_tab(&term);
    assert_eq!(tabs.len(), 1, "one tab left");
    r.left = tabs[0].1;
    r.closed = NOW.load(Relaxed) - base;
    r.peak = PEAK.load(Relaxed) - base;
    r
}

/// The hold ninety-nine of a hundred of `ticks` stay under.
fn p99(mut ticks: Vec<Duration>) -> Duration {
    ticks.sort();
    ticks[ticks.len() * 99 / 100]
}

/// One tab alone flooding, its ticks timed between those of the twenty, so
/// both are timed on the host as loaded as it then is. Its flood outlasts
/// the run.
fn alone(px: &mut [u32]) -> Terminal {
    let mut term = Terminal::new();
    term.on_event(key(u32::from(b'x'), 0));
    term.on_event(key(KEY_BACKSPACE, 0));
    ALONE.bytes().for_each(|b| _ = term.on_event(key(u32::from(b), 0)));
    let _ = timed(&mut term, px, Some(key(KEY_ENTER, 0)));
    term
}

#[test]
fn twenty_tabs_flood_inside_their_bounds_and_closing_frees_them() {
    let r = run();
    if std::env::var("NONOS_TABS_FLOOD").as_deref() == Ok("print") {
        std::println!("{r:?}");
    }
    // Every flood went on, in front or behind: a tab behind once ran
    // nothing until it was brought to the front.
    assert!(r.fewest_writes > 20, "a tab was fed {} writes", r.fewest_writes);
    // A tick runs one tab's slice however many flood, so no key or tick
    // waits longer than behind one flood.
    assert_eq!(r.most_moved, 1, "one tab's output a tick");
    assert!(r.key_held < HELD_MAX, "{r:?}");
    // Measured 1.2 to 1.3 times the tab alone on a quiet host, up to 2.1
    // with two builds beside it: the twenty hold 17 MB the one does not, and
    // a loaded host's caches cost them more. That one tab's output moves a
    // tick is the exact rule; this bound is what a key feels of it, and
    // twenty tabs run in one tick would be twenty times.
    assert!(r.p99 <= r.p99_alone * 3 + Duration::from_millis(10), "{r:?}");
    // Each history inside its bound; all of them inside the heap.
    assert!(r.most_tab <= TAB_MAX, "a tab held {} bytes", r.most_tab);
    assert!(r.peak < HEAP / 8 * 7, "the peak was {} bytes", r.peak);
    // Closing nineteen tabs gives back all they held, the room each took in
    // the list of tabs too: what is left is one tab, its history, and the
    // record of the flood it ran and the line that started it.
    assert!(r.closed <= r.one + r.left + (128 << 10), "{r:?}");
}
