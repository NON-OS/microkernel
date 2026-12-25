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

//! What `ps` and `kill` cost the Terminal on one core with two hundred
//! processes, measured on the host: from the Enter that runs each to the
//! frame that shows the prompt again, how long it takes and the most heap
//! it holds meanwhile above what it held before. Its own binary: the
//! allocator that counts is the process's. NONOS_PS_COST=print prints the
//! table.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::{App, InputEvent, InputKind, PaintBuffer, KEY_BACKSPACE, KEY_ENTER};
use nonos_libc::scene::{set, Scene};
use nonos_libc::show;

struct Counting;

static NOW: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static ALLOCS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is passed to System unchanged; only the counts are kept.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // SAFETY: as System::alloc, with the caller's layout.
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            let now = NOW.fetch_add(l.size(), Relaxed) + l.size();
            PEAK.fetch_max(now, Relaxed);
            ALLOCS.fetch_add(1, Relaxed);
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

/// How many processes the table lists.
const PROCESSES: u32 = 200;
/// Runs of each command; the middle one is kept.
const RUNS: usize = 7;

const W: u32 = 1024;
const H: u32 = 768;

fn key(code: u32) -> InputEvent {
    InputEvent {
        kind: InputKind::KeyDown,
        flags: 0,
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

/// What one command cost.
#[derive(Clone, Copy, Debug)]
pub struct Cost {
    pub us: u128,
    pub peak: usize,
    pub kept: isize,
    pub allocs: usize,
}

/// The machine with `PROCESSES` processes, each with a name of its own.
fn crowd() {
    let procs = (0..PROCESSES)
        .map(|i| {
            let name: &'static str = Box::leak(format!("proc-{i:03}").into_boxed_str());
            (i + 1, name, 0x18, None)
        })
        .collect();
    set(Scene { procs, ..Scene::default() });
}

/// Type `cmd` and run it: the clock and the peak start at the Enter, and
/// stop at the first frame that a further tick leaves as it was.
fn run(term: &mut Terminal, cmd: &str, px: &mut [u32], last: &mut Vec<u32>) -> Cost {
    for b in cmd.bytes() {
        term.on_event(key(u32::from(b)));
    }
    paint(term, px);
    let before = NOW.load(Relaxed);
    PEAK.store(before, Relaxed);
    let allocs = ALLOCS.load(Relaxed);
    let t0 = Instant::now();
    term.on_event(key(KEY_ENTER));
    paint(term, px);
    for _ in 0..400 {
        last.clear();
        last.extend_from_slice(px);
        let _ = term.on_tick();
        paint(term, px);
        if px == last.as_slice() {
            break;
        }
    }
    let us = t0.elapsed().as_micros();
    let kept = NOW.load(Relaxed) as isize - before as isize;
    Cost { us, peak: PEAK.load(Relaxed) - before, kept, allocs: ALLOCS.load(Relaxed) - allocs }
}

/// The middle of `RUNS` runs of `cmd`, each in a fresh Terminal.
fn measured(cmd: &str) -> Cost {
    let mut runs: Vec<Cost> = (0..RUNS)
        .map(|_| {
            show(W, H, "driver.virtio_gpu0");
            let mut term = Terminal::new();
            let mut px = vec![0u32; (W * H) as usize];
            let mut last = Vec::with_capacity(px.len());
            term.on_event(key(u32::from(b'x')));
            term.on_event(key(KEY_BACKSPACE));
            (0..4).for_each(|_| _ = term.on_tick());
            paint(&mut term, &mut px);
            run(&mut term, cmd, &mut px, &mut last)
        })
        .collect();
    runs.sort_by_key(|c| c.us);
    let mut mid = runs[RUNS / 2];
    mid.peak = runs.iter().map(|c| c.peak).max().unwrap_or(0);
    mid
}

#[test]
fn ps_and_kill_with_two_hundred_processes() {
    crowd();
    let cmds = ["ps", "kill 150", "kill proc-150", "kill no-such-name"];
    let costs: Vec<(&str, Cost)> = cmds.iter().map(|&c| (c, measured(c))).collect();
    if std::env::var("NONOS_PS_COST").as_deref() == Ok("print") {
        std::println!(
            "{:<20} {:>8} {:>10} {:>10} {:>7}",
            "command",
            "us",
            "peak",
            "kept",
            "allocs"
        );
        for (c, k) in &costs {
            std::println!("{c:<20} {:>8} {:>10} {:>10} {:>7}", k.us, k.peak, k.kept, k.allocs);
        }
    }
    let (_, ps) = costs[0];
    // The lines ps writes are kept in the scrollback; what it holds above
    // them is gone again by the prompt.
    assert!(ps.kept > 0 && ps.peak < 256 << 10, "ps holds {} bytes at most", ps.peak);
    // Each line left the screen as a copy at the screen's width, given back
    // afterwards, and each row grew as it was padded: 2025 allocations for
    // the 200 processes; now 1253.
    assert!(ps.allocs < 1400, "ps made {} allocations", ps.allocs);
    // kill looks up a name, at most once under each of four prefixes, and
    // reads no process table.
    for (c, k) in &costs[1..] {
        assert!(k.allocs < 200 && k.peak < ps.peak, "{c}: {} allocations", k.allocs);
    }
}
