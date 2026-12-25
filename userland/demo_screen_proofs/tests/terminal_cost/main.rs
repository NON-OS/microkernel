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

//! What starting the Terminal and twenty commands in a row cost it on one
//! core, measured on the host: from the Enter that runs each one, and from
//! before the Terminal is made, to the frame that shows the prompt, how long
//! it takes and the most heap it holds meanwhile above what it held before. Its own binary: the allocator that counts is
//! the process's. NONOS_TERMINAL_COST=print prints the table.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::time::Instant;

use demo_screen_proofs::term::Terminal;
use nonos_app_skeleton::{App, InputEvent, InputKind, PaintBuffer, KEY_BACKSPACE, KEY_ENTER};
use nonos_libc::show;

struct Counting;

static NOW: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static TOP: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is passed to System unchanged; only the counts are kept.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // SAFETY: as System::alloc, with the caller's layout.
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            let now = NOW.fetch_add(l.size(), Relaxed) + l.size();
            PEAK.fetch_max(now, Relaxed);
            TOP.fetch_max(now, Relaxed);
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

/// Twenty commands a person types in a row, none of which waits on the net.
const COMMANDS: [&str; 20] = [
    "echo hello world",
    "pwd",
    "ls",
    "cd /",
    "ls",
    "cd",
    "whoami",
    "date",
    "env",
    "ps",
    "help",
    "history",
    "neofetch",
    "seq 1 500",
    "alias ll=ls",
    "type ls",
    "which ps",
    "version",
    "about",
    "motd",
];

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

/// What one command cost: microseconds to the prompt, the most heap held
/// above the bytes held before it, the ticks it took.
pub struct Cost {
    pub us: u128,
    pub peak: usize,
    pub kept: isize,
    pub ticks: usize,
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
    let t0 = Instant::now();
    term.on_event(key(KEY_ENTER));
    let ticks = settle(term, px, last);
    let us = t0.elapsed().as_micros();
    let kept = NOW.load(Relaxed) as isize - before as isize;
    Cost { us, peak: PEAK.load(Relaxed) - before, kept, ticks }
}

/// A session: what the start cost up to the first prompt, every command in
/// order with what it cost, and the most heap the whole of it held.
pub struct Session {
    pub start: Cost,
    pub commands: Vec<(&'static str, Cost)>,
    pub top: usize,
}

/// Tick until a tick leaves the frame as it was, at most 400 times.
fn settle(term: &mut Terminal, px: &mut [u32], last: &mut Vec<u32>) -> usize {
    let mut ticks = 0;
    paint(term, px);
    loop {
        last.clear();
        last.extend_from_slice(px);
        let _ = term.on_tick();
        paint(term, px);
        ticks += 1;
        if px == last.as_slice() || ticks == 400 {
            return ticks;
        }
    }
}

/// Open the Terminal and run every command, timing the start from before
/// the Terminal is made to the frame that holds the prompt.
pub fn session() -> Session {
    show(W, H, "driver.virtio_gpu0");
    let mut px = vec![0u32; (W * H) as usize];
    let mut last = Vec::with_capacity(px.len());
    let before = NOW.load(Relaxed);
    PEAK.store(before, Relaxed);
    TOP.store(before, Relaxed);
    let t0 = Instant::now();
    let mut term = Terminal::new();
    // A key typed in the street steps into the shell; the line is left empty.
    term.on_event(key(u32::from(b'x')));
    term.on_event(key(KEY_BACKSPACE));
    let ticks = settle(&mut term, &mut px, &mut last);
    let us = t0.elapsed().as_micros();
    let kept = NOW.load(Relaxed) as isize - before as isize;
    let start = Cost { us, peak: PEAK.load(Relaxed) - before, kept, ticks };
    let commands = COMMANDS.iter().map(|&c| (c, run(&mut term, c, &mut px, &mut last))).collect();
    Session { start, commands, top: TOP.load(Relaxed) - before }
}

#[test]
fn twenty_commands_in_a_row() {
    let Session { start, commands: costs, top } = session();
    if std::env::var("NONOS_TERMINAL_COST").as_deref() == Ok("print") {
        std::println!("{:<20} {:>8} {:>11} {:>11} {:>5}", "command", "us", "peak", "kept", "ticks");
        let rows = std::iter::once(("(start to prompt)", &start))
            .chain(costs.iter().map(|(c, k)| (*c, k)));
        for (c, k) in rows {
            std::println!("{c:<20} {:>8} {:>11} {:>11} {:>5}", k.us, k.peak, k.kept, k.ticks);
        }
        std::println!("most heap held over the session: {top}");
    }
    assert!(start.ticks < 400, "the Terminal never came to its prompt");
    assert_eq!(costs.len(), 20);
    assert!(costs.iter().all(|(_, k)| k.ticks < 400), "a command never came back to the prompt");
    // What the session keeps is its scrollback: short lines cost what they
    // say. A line kept at the screen's width held 1.97 MB after these
    // twenty, 1.72 MB of it for seq's 500 lines; now 145 KB and 101 KB.
    let kept: isize = costs.iter().map(|(_, k)| k.kept).sum();
    assert!(kept < 512 << 10, "the session keeps {kept} bytes");
    let (_, seq) = costs.iter().find(|(c, _)| c.starts_with("seq")).expect("seq ran");
    assert!(seq.kept < 256 << 10 && seq.peak < 512 << 10, "seq keeps {} bytes", seq.kept);
    // A 256 MiB machine gives the kernel heap 96 MiB. From the start to
    // the twentieth prompt the Terminal held 2.48 MB at most while lines
    // kept the screen's width; now 658 KB.
    assert!(top < 1 << 20, "the session held {top} bytes at most");
}
