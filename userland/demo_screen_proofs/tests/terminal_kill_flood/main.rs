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

//! A program flooding the Terminal with output, killed with Ctrl+C, on the
//! host: the prompt is back, and all the Terminal held for the program is
//! given back, within a second (thirty-three ticks of 30 ms, and as long on
//! the host's clock); what is left is the lines the screen keeps of it, its
//! history inside the tab's bound. The program is a child the libc
//! stand-in names, printing as fast as it is read until it is killed. Its
//! own binary: the allocator that counts is the process's.
//! NONOS_KILL_FLOOD=print prints the numbers.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};

use demo_screen_proofs::job_probe::{in_front, jobs, put_in_front};
use demo_screen_proofs::tab_probe::history_held;
use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::{App, InputEvent, InputKind, PaintBuffer, KEY_BACKSPACE, MOD_CTRL};
use nonos_libc::{clock_runs, host_child_calls, host_child_flood, host_child_state, show};

struct Counting;

static NOW: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is passed to System unchanged; only the count is kept.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // SAFETY: as System::alloc, with the caller's layout.
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            NOW.fetch_add(l.size(), Relaxed);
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
const PID: u32 = 77;
const SIGINT: u64 = 2;
/// Ticks the program floods for: at 30 ms a tick, nine seconds.
const FLOOD_TICKS: usize = 300;
/// A second of ticks, 30 ms each.
const SECOND_TICKS: usize = 33;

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

#[derive(Debug, Default)]
struct Run {
    /// What the program's output had grown the heap and the history by
    /// when it was killed.
    grown: usize,
    history: usize,
    /// Ticks, and time on the host's clock, from Ctrl+C to the prompt with
    /// the program's job gone and the heap back.
    ticks: usize,
    took: Duration,
    /// What the heap holds then beyond the start, and the history it holds.
    left: isize,
    history_left: usize,
}

fn run() -> Run {
    show(W, H, "driver.virtio_gpu0");
    // A tick reads the program for as long as the clock allows, so the
    // clock runs as the Terminal's does.
    clock_runs();
    let mut px = vec![0u32; (W * H) as usize];
    let mut term = Terminal::new();
    term.on_event(key(u32::from(b'x'), 0));
    term.on_event(key(KEY_BACKSPACE, 0));
    paint(&mut term, &mut px);
    host_child_flood(u64::from(PID), b"a program printing as fast as it is read\n");
    let _ = host_child_calls();
    let start = NOW.load(Relaxed);
    let history_start = history_held(&term);
    put_in_front(&mut term, "flood", Some(PID));
    for _ in 0..FLOOD_TICKS {
        let _ = term.on_tick();
    }
    paint(&mut term, &mut px);
    let mut r = Run {
        grown: NOW.load(Relaxed) - start,
        history: history_held(&term) - history_start,
        ..Run::default()
    };
    let t0 = Instant::now();
    term.on_event(key(u32::from(b'c'), MOD_CTRL));
    paint(&mut term, &mut px);
    while r.ticks < SECOND_TICKS * 4 {
        let _ = term.on_tick();
        paint(&mut term, &mut px);
        r.ticks += 1;
        if !in_front(&term) && jobs(&term) == 0 {
            break;
        }
    }
    r.took = t0.elapsed();
    r.history_left = history_held(&term) - history_start;
    r.left = NOW.load(Relaxed) as isize - start as isize;
    assert_eq!(host_child_calls(), [(u64::from(PID), "kill", SIGINT)], "Ctrl+C killed it");
    assert_eq!(host_child_state(u64::from(PID)), Some((false, true)), "it ended");
    r
}

#[test]
fn a_killed_flood_gives_back_all_it_held_within_a_second() {
    let r = run();
    if std::env::var("NONOS_KILL_FLOOD").as_deref() == Ok("print") {
        std::println!("{r:?}");
    }
    assert!(r.history > 256 << 10, "it flooded: the history grew {} bytes", r.history);
    assert!(r.ticks <= SECOND_TICKS, "the prompt came back after {} ticks", r.ticks);
    assert!(r.took < Duration::from_secs(1), "the prompt came back after {:?}", r.took);
    // All that is left of the program is the lines the screen keeps of it,
    // and the line that says it ended.
    assert!(r.left <= (r.history_left + (64 << 10)) as isize, "{r:?}");
    // The kill stops the growth: past what the flood had grown it by, only
    // the ^C and the line that says it ended.
    assert!(r.left <= (r.grown + (4 << 10)) as isize, "{r:?}");
}
