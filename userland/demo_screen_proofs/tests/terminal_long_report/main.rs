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

//! A program with a long report, about 23 MB of test lines, run in the
//! Terminal on the host at 1920x1080 with the clock running: how much of
//! each 30 ms tick goes to reading it, how long a key waits for its frame
//! while it prints and once it has ended, how soon Ctrl+C gives the prompt
//! back, and the same while the window is dragged to a new size on every
//! frame, and while a new tab and a second window open beside it. Each step
//! is what the window's loop does: a key or a tick, then the frame.
//! NONOS_LONG_REPORT=print prints the numbers.

use std::time::{Duration, Instant};

use demo_screen_proofs::job_probe::{jobs, lines, put_in_front};
use demo_screen_proofs::tab_probe::each_tab;
use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::{
    App, InputEvent, InputKind, PaintBuffer, KEY_BACKSPACE, MOD_CTRL, MOD_SHIFT,
};
use nonos_libc::{clock_runs, host_child_prints, show};

const W: u32 = 1920;
const H: u32 = 1080;
const LINE: &[u8] = b"test runner::screens::half::a_window_keeps_its_place ... ok\n";
const REPORT: usize = 23 << 20;
/// Ticks given at most: at 30 ms a tick, an hour.
const TICKS_MAX: usize = 120_000;
/// The longest a key may wait for its frame.
const KEY_MAX: Duration = Duration::from_millis(100);
/// The least of a 30 ms tick a report waiting to be read is given.
const READ_LEAST: Duration = Duration::from_millis(16);
/// Ctrl+Shift+T, the key that opens a tab.
const NEW_TAB: u32 = 0x54;

/// What else happens while the report prints.
#[derive(Clone, Copy, PartialEq)]
enum Beside {
    Nothing,
    /// The window is dragged to a new size on every frame.
    Resized,
    /// A tab opens on top of it, and a second window opens and draws.
    Opened,
}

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
    paint_at(term, px, (W, H));
}

fn paint_at(term: &mut Terminal, px: &mut [u32], (w, h): (u32, u32)) {
    let mut fb =
        PaintBuffer { pixels: &mut px[..(w * h) as usize], stride_words: w, width: w, height: h };
    term.paint(&mut fb);
}

/// The size a window dragged by its corner has at frame `i`.
fn dragged(i: usize) -> (u32, u32) {
    (W / 2 + (i % 40) as u32 * 11, H / 2 + (i % 30) as u32 * 13)
}

/// A key and its frame, timed.
fn press(term: &mut Terminal, px: &mut [u32], e: InputEvent) -> Duration {
    let t0 = Instant::now();
    term.on_event(e);
    paint(term, px);
    t0.elapsed()
}

#[derive(Debug, Default)]
struct Run {
    /// Ticks the report took to the prompt.
    ticks: usize,
    /// The middle of what the ticks took, the frame aside.
    tick_middle: Duration,
    /// The longest a tick and its frame held the Terminal, and so the most a
    /// key pressed then waited before its turn.
    tick_held: Duration,
    /// The longest a key pressed while it printed took to its frame.
    key_during: Duration,
    /// From the first key after the prompt is back to its frame.
    key_after: Duration,
    /// From Ctrl+C to the prompt, and the ticks between.
    stop: Option<(Duration, usize)>,
    /// From the key that opens a tab to its frame, and from a second
    /// window's start to its first frame.
    opened: Option<(Duration, Duration)>,
}

fn run(pid: u32, stop_after: Option<usize>, beside: Beside) -> Run {
    show(W, H, "driver.virtio_gpu0");
    clock_runs();
    let mut px = vec![0u32; (W * H) as usize];
    let mut term = Terminal::new();
    term.on_event(key(u32::from(b'x'), 0));
    term.on_event(key(KEY_BACKSPACE, 0));
    paint(&mut term, &mut px);
    host_child_prints(u64::from(pid), LINE, REPORT);
    put_in_front(&mut term, "r-test", Some(pid));
    let mut r = Run::default();
    let mut stopped: Option<(Instant, usize)> = None;
    let mut took = Vec::new();
    let held = |t: &Terminal| each_tab(t).iter().any(|&(_, _, held)| held);
    while r.ticks < TICKS_MAX && (held(&term) || jobs(&term) > 0) {
        if beside == Beside::Opened && r.ticks == 3 {
            let tab = press(&mut term, &mut px, key(NEW_TAB, MOD_CTRL | MOD_SHIFT));
            let t0 = Instant::now();
            let mut second = Terminal::new();
            let mut other = vec![0u32; px.len()];
            paint(&mut second, &mut other);
            r.opened = Some((tab, t0.elapsed()));
        }
        if stop_after == Some(r.ticks) {
            let k = press(&mut term, &mut px, key(u32::from(b'c'), MOD_CTRL));
            stopped = Some((Instant::now() - k, r.ticks));
        } else if r.ticks % 64 == 7 {
            r.key_during = r.key_during.max(press(&mut term, &mut px, key(u32::from(b'q'), 0)));
        }
        let t0 = Instant::now();
        let _ = term.on_tick();
        took.push(t0.elapsed());
        match beside {
            Beside::Resized => paint_at(&mut term, &mut px, dragged(r.ticks)),
            _ => paint(&mut term, &mut px),
        }
        r.tick_held = r.tick_held.max(t0.elapsed());
        r.ticks += 1;
    }
    took.sort();
    r.tick_middle = took.get(took.len() / 2).copied().unwrap_or_default();
    r.stop = stopped.map(|(at, tick)| (at.elapsed(), r.ticks - tick));
    r.key_after = press(&mut term, &mut px, key(u32::from(b'e'), 0));
    assert!(!held(&term), "the report ended: {:?}", lines(&term).last());
    r
}

#[test]
fn a_key_is_answered_while_a_long_report_prints_and_after_it() {
    let whole = run(91, None, Beside::Nothing);
    let stopped = run(92, Some(5), Beside::Nothing);
    let resized = run(93, None, Beside::Resized);
    let opened = run(94, None, Beside::Opened);
    if std::env::var("NONOS_LONG_REPORT").as_deref() == Ok("print") {
        std::println!("whole:   {whole:?}");
        std::println!("stopped: {stopped:?}");
        std::println!("resized: {resized:?}");
        std::println!("opened:  {opened:?}");
    }
    // Read 64 KiB or 8 ms a tick, whichever came first, a report of 23 MB
    // took 368 ticks or more, eleven seconds at the least, its typed lines
    // going to it meanwhile; a tick here gave it 2 ms in a release build.
    assert!(whole.tick_middle >= READ_LEAST, "a tick read for {:?}", whole.tick_middle);
    for r in [&whole, &stopped, &resized, &opened] {
        assert!(r.tick_held < KEY_MAX, "a tick held the Terminal {:?}", r.tick_held);
        assert!(r.key_during < KEY_MAX, "a key took {:?}", r.key_during);
        assert!(r.key_after < KEY_MAX, "the first key after took {:?}", r.key_after);
    }
    let (tab, window) = opened.opened.expect("a tab and a window opened while it printed");
    assert!(tab < KEY_MAX && window < KEY_MAX, "the tab took {tab:?}, the window {window:?}");
    let (took, ticks) = stopped.stop.expect("Ctrl+C was pressed while it printed");
    assert!(ticks <= 2 && took < Duration::from_millis(200), "{ticks} ticks, {took:?}");
}
