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

//! A command that prints a hundred thousand lines, in the Terminal on one
//! core, measured on the host: the longest the Terminal is held by one key
//! or one tick while it prints (the screen answers nothing meanwhile), the
//! ticks it takes, how soon Ctrl+C gives the prompt back, and the most heap
//! it holds. Its own binary: the allocator that counts is the process's.
//! NONOS_FLOOD=print prints the numbers.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};

use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::{
    App, InputEvent, InputKind, PaintBuffer, KEY_BACKSPACE, KEY_ENTER, MOD_CTRL,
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

const W: u32 = 1024;
const H: u32 = 768;
const FLOOD: &str = "seq 1 100000";
/// Ticks given at most; at 30 ms a tick, two minutes.
const TICKS_MAX: usize = 4000;
/// The longest one key or one tick, with its frame, may hold the Terminal.
const HELD_MAX: Duration = Duration::from_millis(100);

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

/// A Terminal at its prompt, painted once.
fn opened(px: &mut [u32]) -> Terminal {
    show(W, H, "driver.virtio_gpu0");
    let mut term = Terminal::new();
    term.on_event(key(u32::from(b'x'), 0));
    term.on_event(key(KEY_BACKSPACE, 0));
    (0..4).for_each(|_| _ = term.on_tick());
    paint(&mut term, px);
    term
}

/// What a run cost.
#[derive(Debug, Default)]
struct Run {
    /// The longest one key or one tick, with its frame, held the Terminal.
    held: Duration,
    /// Ticks from the Enter to the prompt.
    ticks: usize,
    /// From Ctrl+C to the frame with the prompt, and the ticks in between.
    stop: Option<(Duration, usize)>,
    peak: usize,
    kept: isize,
}

/// One step: a key or a tick, then the frame; how long it took.
fn timed(term: &mut Terminal, px: &mut [u32], event: Option<InputEvent>) -> (Duration, bool) {
    let t0 = Instant::now();
    let busy = match event {
        Some(e) => {
            term.on_event(e);
            true
        }
        None => term.on_tick(),
    };
    paint(term, px);
    (t0.elapsed(), busy)
}

/// Run FLOOD; Ctrl+C after `stop_after` ticks, when given. Each tick is
/// timed with its frame; the prompt is back at the first tick that leaves
/// the frame as it was.
fn flood(stop_after: Option<usize>) -> Run {
    let mut px = vec![0u32; (W * H) as usize];
    let mut last = Vec::with_capacity(px.len());
    let mut term = opened(&mut px);
    FLOOD.bytes().for_each(|b| _ = term.on_event(key(u32::from(b), 0)));
    paint(&mut term, &mut px);
    let before = NOW.load(Relaxed);
    PEAK.store(before, Relaxed);
    let mut run = Run::default();
    let (enter, _) = timed(&mut term, &mut px, Some(key(KEY_ENTER, 0)));
    run.held = enter;
    let mut stopped_at: Option<(Instant, usize)> = None;
    while run.ticks < TICKS_MAX {
        if stop_after == Some(run.ticks) && stopped_at.is_none() {
            let (k, _) = timed(&mut term, &mut px, Some(key(u32::from(b'c'), MOD_CTRL)));
            run.held = run.held.max(k);
            stopped_at = Some((Instant::now() - k, run.ticks));
        }
        last.clear();
        last.extend_from_slice(&px);
        let (t, _) = timed(&mut term, &mut px, None);
        run.held = run.held.max(t);
        run.ticks += 1;
        if px == last {
            break;
        }
    }
    run.stop = stopped_at.map(|(at, tick)| (at.elapsed(), run.ticks - tick));
    run.peak = PEAK.load(Relaxed) - before;
    run.kept = NOW.load(Relaxed) as isize - before as isize;
    run
}

#[test]
fn a_hundred_thousand_lines_leave_the_screen_and_ctrl_c_their_turn() {
    let whole = flood(None);
    let stopped = flood(Some(5));
    if std::env::var("NONOS_FLOOD").as_deref() == Ok("print") {
        std::println!("whole:   {whole:?}");
        std::println!("stopped: {stopped:?}");
    }
    assert!(whole.ticks < TICKS_MAX, "the flood came to its end");
    // Written in one go it held the Terminal 134 ms here, the frame and
    // the keys waiting, and ended before Ctrl+C was read; now a slice a tick.
    // Sliced, the longest hold of a run measured 27 to 67 ms over 128 runs
    // on a four-core host under load, so the bound sits above that spread
    // and below the 134 ms of the unsliced write.
    for run in [&whole, &stopped] {
        assert!(run.held < HELD_MAX, "held {:?}", run.held);
    }
    assert!(whole.ticks > 10, "it took {} ticks, so a key had its turn", whole.ticks);
    // Ctrl+C is read at the next key and ends it at the next tick: a tick
    // is 30 ms, so the prompt is back well inside 200 ms.
    let (took, ticks) = stopped.stop.expect("Ctrl+C was pressed while it ran");
    assert!(ticks <= 2 && took < Duration::from_millis(200), "{ticks} ticks, {took:?}");
    assert!(stopped.ticks < whole.ticks, "it stopped before its end");
    // The screen keeps its last 3000 rows, whatever is printed.
    for run in [&whole, &stopped] {
        assert!(run.peak < 1 << 20 && run.kept < 1 << 20, "{run:?}");
    }
}
